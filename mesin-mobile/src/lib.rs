//! Mesin Zevrigo Node Mobile (RENCANA_NODE_MOBILE.md): node dan penambang dijalankan sebagai LIBRARY di proses
//! yang sama (BUKAN sidecar proses terpisah seperti `mesin` desktop) -- Android tidak mendukung sidecar biner
//! eksternal dengan baik (Q335).
//!
//! Berbeda dari `mesin` desktop (yang mem-parsing baris stdout proses anak node/miner) dalam DUA hal, karena kita
//! tidak punya proses anak terpisah untuk diamati:
//! - **Tinggi lokal/jaringan**: dipantau lewat RPC (sama seperti desktop), bukan parsing stdout.
//! - **Jumlah rekan**: TIDAK ADA RPC untuk ini (`get_chain_info` tidak membawanya, lihat `zevrigo-rpc`). Desktop
//!   menghitungnya dari baris log `rekan terhubung`/`rekan terputus` (`apps/node/src/p2p/mod.rs`). Di sini kita
//!   pasang `tracing::Subscriber` (bukan `tracing_subscriber::fmt` global seperti CLI `zevrigo-node`, yang TIDAK
//!   dipanggil oleh `daemon::run_cancellable`/`run` -- itu tanggung jawab pemanggil, jadi bebas bentrok) dengan
//!   layer kustom yang mencegat event tracing "rekan terhubung"/"rekan terputus" langsung in-process. Ini lebih
//!   bersih dan tidak rapuh terhadap format teks dibanding parsing stdout.

#![forbid(unsafe_code)]

use std::collections::VecDeque;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, AtomicU32, AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread::{self, JoinHandle};
use std::time::{Duration, Instant, SystemTime, UNIX_EPOCH};

use serde::{Deserialize, Serialize};
use tokio::runtime::Runtime;
use tokio::sync::oneshot;
use tracing::field::{Field, Visit};
use tracing::{Event, Subscriber};
use tracing_subscriber::layer::{Context, Layer};
use zevrigo_miner::{Miner, Round};
use zevrigo_node::daemon::{self, Config as NodeConfig, DaemonError};
use zevrigo_primitives::Network;
use zevrigo_rpc::{Hex32, KindNumber, RpcClient};
use zevrigo_wallet_core::{AddressError, decode_address};

/// RPC lokal node mobile (bawaan regtest, sama dengan port tetap di [`Mesin::nyalakan_node`]).
const RPC_LOKAL: &str = "http://127.0.0.1:28801";
/// Baris log paling banyak yang disimpan (sama dengan desktop, `MAKS_LOG`).
const MAKS_LOG: usize = 500;
/// Blok terakhir paling banyak yang ditampilkan (sama dengan desktop, `MAKS_BLOK`).
const MAKS_BLOK: usize = 5;
/// Nama berkas pengaturan di folder data (sama pola dengan desktop, nama berbeda agar tidak bentrok format).
const BERKAS_PENGATURAN: &str = "pengaturan-zevrigo-node-mobile.json";
/// Jeda antar blok yang diizinkan (sama dengan desktop).
const JEDA_SAH: [u64; 3] = [60, 120, 300];
/// Jumlah nonce PoW dev regtest per template (sama dengan `zevrigo-miner` CLI bawaan).
const ATTEMPTS_PER_TEMPLATE: u64 = 1_000_000;
/// Gerbang RPC publik jaringan demo regtest (tinggi jaringan), sama dengan `mesin` desktop.
const RPC_PUBLIK: &str = "https://zevrigo-regtest-gerbang-rpc.zevrigo.online";

/// Waktu sekarang dalam milidetik Unix.
fn sekarang_ms() -> u64 {
    SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_or(0, |d| u64::try_from(d.as_millis()).unwrap_or(u64::MAX))
}

/// Mengunci mutex; mutex yang beracun (utas lain panik) tetap dipakai (pola sama dengan `mesin` desktop).
fn kunci<T>(mutex: &Mutex<T>) -> std::sync::MutexGuard<'_, T> {
    mutex
        .lock()
        .unwrap_or_else(std::sync::PoisonError::into_inner)
}

/// Keadaan node untuk antarmuka.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeadaanNode {
    /// `mati`, `menyala`, `menyambung`, `mengejar`, `sinkron`, atau `galat` (status sama dengan desktop).
    pub status: &'static str,
    /// Tinggi chain lokal, atau `None` bila node belum menjawab RPC.
    pub tinggi_lokal: Option<u64>,
    /// Tinggi jaringan dari gerbang RPC publik, atau `None` bila belum terbaca.
    pub tinggi_jaringan: Option<u64>,
    /// Jumlah rekan P2P tersambung sekarang.
    pub rekan: u32,
    /// Folder data node (tampilan saja, bukan diubah dari sini).
    pub folder_data: String,
    /// Pesan galat terakhir (hanya ada bila `status == "galat"`).
    pub pesan_galat: Option<String>,
}

/// Blok yang ditemukan penambang.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BlokDitemukan {
    /// Tinggi blok.
    pub tinggi: u64,
    /// ID blok (hex).
    pub id_blok: String,
    /// Waktu ditemukan (milidetik Unix).
    pub waktu: u64,
}

/// Keadaan penambang untuk antarmuka.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KeadaanTambang {
    /// `berhenti`, `menambang`, `menunggu`, atau `galat`.
    pub status: &'static str,
    /// Alamat hadiah yang sedang dipakai, atau `None` bila belum pernah dimulai.
    pub alamat: Option<String>,
    /// Jeda antar putaran tambang (detik): 60, 120, atau 300.
    pub jeda_detik: u64,
    /// Sisa detik sebelum putaran berikutnya (hanya ada saat `status == "menunggu"`).
    pub sisa_jeda_detik: Option<u64>,
    /// Jumlah blok diterima sejak `mulai_tambang` terakhir.
    pub blok_sesi_ini: u64,
    /// Blok terakhir yang ditemukan (maks [`MAKS_BLOK`], terbaru lebih dulu).
    pub blok_terakhir: Vec<BlokDitemukan>,
    /// Pesan galat terakhir (hanya ada bila `status == "galat"`).
    pub pesan_galat: Option<String>,
}

/// Satu baris log untuk antarmuka.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct BarisLog {
    /// Waktu (milidetik Unix), selalu naik.
    pub waktu: u64,
    /// `node`, `penambang`, atau `aplikasi`.
    pub sumber: &'static str,
    /// `info`, `peringatan`, atau `galat`.
    pub tingkat: &'static str,
    /// Isi baris.
    pub teks: String,
}

/// Pengaturan yang disimpan di folder data (sama pola dengan desktop, tanpa `tema` -- antarmuka mobile tidak
/// punya pilihan tema saat ini).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase", default)]
pub struct Pengaturan {
    /// Alamat hadiah tambang.
    pub alamat_hadiah: String,
    /// Jeda antar putaran tambang (detik): 60, 120, atau 300.
    pub jeda_detik: u64,
}

impl Default for Pengaturan {
    fn default() -> Self {
        Self {
            alamat_hadiah: String::new(),
            jeda_detik: 120,
        }
    }
}

impl Pengaturan {
    /// Pengaturan dengan nilai di luar pilihan dikembalikan ke bawaan.
    fn rapikan(mut self) -> Self {
        if !JEDA_SAH.contains(&self.jeda_detik) {
            self.jeda_detik = 120;
        }
        self.alamat_hadiah = self.alamat_hadiah.trim().chars().take(200).collect();
        self
    }

    fn dari_json(teks: &str) -> Self {
        serde_json::from_str::<Self>(teks).unwrap_or_default().rapikan()
    }
}

/// Hasil pemeriksaan alamat hadiah.
#[derive(Clone, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct HasilPeriksaAlamat {
    /// `true` bila alamat sah untuk regtest.
    pub sah: bool,
    /// `kosong`, `format`, atau `jaringan-lain` bila tidak sah.
    pub alasan: Option<&'static str>,
}

/// Mengurai alamat hadiah regtest menjadi hasil pemeriksaan (tidak mengembalikan payload -- dipakai ulang oleh
/// `mulai_tambang` lewat `decode_address` langsung).
#[must_use]
pub fn periksa_alamat(alamat: &str) -> HasilPeriksaAlamat {
    let alamat = alamat.trim();
    if alamat.is_empty() {
        return HasilPeriksaAlamat {
            sah: false,
            alasan: Some("kosong"),
        };
    }
    match decode_address(Network::Regtest, alamat) {
        Ok(_) => HasilPeriksaAlamat {
            sah: true,
            alasan: None,
        },
        Err(AddressError::WrongNetwork) => HasilPeriksaAlamat {
            sah: false,
            alasan: Some("jaringan-lain"),
        },
        Err(_) => HasilPeriksaAlamat {
            sah: false,
            alasan: Some("format"),
        },
    }
}

/// Tingkat baris log dari tingkat `tracing` suatu event.
const fn tingkat_dari_tracing(level: &tracing::Level) -> &'static str {
    match *level {
        tracing::Level::ERROR => "galat",
        tracing::Level::WARN => "peringatan",
        _ => "info",
    }
}

/// Visitor `tracing::Event` yang menyalin pesan (`message`) event sebagai teks baris log.
#[derive(Default)]
struct AmbilPesan {
    pesan: String,
}

impl Visit for AmbilPesan {
    fn record_debug(&mut self, field: &Field, value: &dyn std::fmt::Debug) {
        if field.name() == "message" {
            use std::fmt::Write as _;
            let _ = write!(self.pesan, "{value:?}");
        }
    }
}

/// Penampung log dengan waktu yang selalu naik (sama pola dengan desktop, `PenampungLog`).
#[derive(Debug, Default)]
struct PenampungLog {
    baris: VecDeque<BarisLog>,
    terakhir: u64,
}

impl PenampungLog {
    fn tambah(&mut self, sumber: &'static str, tingkat: &'static str, teks: &str) {
        let waktu = sekarang_ms().max(self.terakhir.saturating_add(1));
        self.terakhir = waktu;
        self.baris.push_back(BarisLog {
            waktu,
            sumber,
            tingkat,
            teks: teks.chars().take(2000).collect(),
        });
        while self.baris.len() > MAKS_LOG {
            self.baris.pop_front();
        }
    }

    fn sejak(&self, waktu: Option<u64>) -> Vec<BarisLog> {
        self.baris
            .iter()
            .filter(|b| waktu.is_none_or(|w| b.waktu > w))
            .cloned()
            .collect()
    }
}

/// Layer `tracing` yang mencegat event node ("rekan terhubung"/"rekan terputus" dari `apps/node/src/p2p/mod.rs`)
/// untuk menghitung rekan dan menulis log, selama node milik [`Mesin`] ini sedang berjalan. Dipasang sebagai
/// subscriber global sekali per proses ([`pasang_tracing`]) -- CLI `zevrigo-node` TIDAK memasang subscriber di
/// dalam `daemon::run`/`run_cancellable` sendiri (lihat `apps/node/src/main.rs`), jadi aman dipasang di sini.
struct LayerRekan {
    rekan: Arc<AtomicU32>,
    log: Arc<Mutex<PenampungLog>>,
    /// `true` selagi ADA node milik mesin manapun yang sedang berjalan di proses ini -- event di luar jendela ini
    /// (sebelum nyala / sesudah mati) diabaikan supaya tidak mencatat log basi ke mesin yang salah.
    aktif: Arc<AtomicBool>,
}

impl<S: Subscriber> Layer<S> for LayerRekan {
    fn on_event(&self, event: &Event<'_>, _ctx: Context<'_, S>) {
        if !self.aktif.load(Ordering::Relaxed) {
            return;
        }
        let mut pesan = AmbilPesan::default();
        event.record(&mut pesan);
        if pesan.pesan.is_empty() {
            return;
        }
        if pesan.pesan.contains("rekan terhubung") {
            self.rekan.fetch_add(1, Ordering::Relaxed);
        } else if pesan.pesan.contains("rekan terputus") {
            let _ = self.rekan.try_update(Ordering::Relaxed, Ordering::Relaxed, |r| Some(r.saturating_sub(1)));
        }
        let tingkat = tingkat_dari_tracing(event.metadata().level());
        kunci(&self.log).tambah("node", tingkat, &pesan.pesan);
    }
}

/// Memasang [`LayerRekan`] sebagai subscriber tracing global, sekali per proses (panggilan berikutnya diabaikan
/// oleh `tracing::subscriber::set_global_default`, aman dipanggil berkali-kali dari banyak [`Mesin`]).
fn pasang_tracing(rekan: Arc<AtomicU32>, log: Arc<Mutex<PenampungLog>>, aktif: Arc<AtomicBool>) {
    use tracing_subscriber::layer::SubscriberExt as _;
    use tracing_subscriber::util::SubscriberInitExt as _;
    let _ = tracing_subscriber::registry()
        .with(LayerRekan { rekan, log, aktif })
        .try_init();
}

/// Node yang sedang berjalan di utas latar.
struct NodeBerjalan {
    /// Mengirim ke sini membuat node berhenti bersih (lihat `daemon::run_cancellable`).
    stop: Option<oneshot::Sender<()>>,
    gagang: JoinHandle<Result<(), DaemonError>>,
}

/// Penambang yang sedang berjalan di utas latar.
struct TambangBerjalan {
    /// Diset `true` oleh [`Mesin::hentikan_tambang`]; penambang berhenti di antara putaran (lihat
    /// `Miner::run_cancellable`).
    stop: Arc<AtomicBool>,
    /// `putar_tambang` (loop luar, bukan `Miner::run_cancellable` langsung) tidak mengembalikan nilai berguna --
    /// hasil tiap putaran sudah ditulis ke `tambang`/`log` lewat mutex di dalam loop itu sendiri.
    gagang: JoinHandle<()>,
}

/// Klien RPC dengan runtime tokio sendiri (dipakai dari utas biasa, pola sama dengan `mesin` desktop).
struct Rpc {
    runtime: Runtime,
    klien: RpcClient,
}

impl Rpc {
    fn baru(url: &str) -> Option<Self> {
        let runtime = tokio::runtime::Builder::new_current_thread().enable_all().build().ok()?;
        let klien = runtime.block_on(async { RpcClient::new(url) }).ok()?;
        Some(Self { runtime, klien })
    }

    fn tinggi(&self) -> Option<u64> {
        self.runtime.block_on(self.klien.get_chain_info()).ok().map(|info| info.height)
    }
}

/// Pengamatan node dari pemantau.
#[derive(Debug, Default)]
struct Pantau {
    tinggi_lokal: Option<u64>,
    tinggi_jaringan: Option<u64>,
    galat: Option<String>,
}

/// Keadaan penambang yang dibagi utas penambang dan perintah.
#[derive(Debug)]
struct Tambang {
    status: &'static str,
    alamat: Option<String>,
    jeda: u64,
    sisa: Option<u64>,
    blok_sesi: u64,
    blok: Vec<BlokDitemukan>,
    galat: Option<String>,
}

impl Default for Tambang {
    fn default() -> Self {
        Self {
            status: "berhenti",
            alamat: None,
            jeda: 120,
            sisa: None,
            blok_sesi: 0,
            blok: Vec::new(),
            galat: None,
        }
    }
}

/// Mesin aplikasi mobile: satu per proses, dibagi semua perintah lewat `Arc`.
#[derive(Default)]
pub struct Mesin {
    folder: Mutex<PathBuf>,
    node: Mutex<Option<NodeBerjalan>>,
    node_rekan: Arc<AtomicU32>,
    node_aktif_tracing: Arc<AtomicBool>,
    pantau: Mutex<Pantau>,
    log: Arc<Mutex<PenampungLog>>,
    tambang: Mutex<Tambang>,
    /// Handle utas penambang, terpisah dari `tambang` (keadaan) supaya `putar_tambang` bisa mengunci `tambang`
    /// tanpa menunggu mutex ini (yang dikunci selama proses dari `mulai_tambang`/`hentikan_tambang` saja).
    tambang_proses: Mutex<Option<TambangBerjalan>>,
    /// Naik setiap kali penambangan dimulai atau dihentikan; utas penambang lama berhenti bila nilainya berubah.
    putaran: AtomicU64,
}

impl Mesin {
    /// Mesin baru, node belum menyala.
    #[must_use]
    pub fn baru() -> Arc<Self> {
        let mesin = Arc::new(Self::default());
        pasang_tracing(
            Arc::clone(&mesin.node_rekan),
            Arc::clone(&mesin.log),
            Arc::clone(&mesin.node_aktif_tracing),
        );
        mesin
    }

    /// Menambah satu baris log dari `sumber` (`node`, `penambang`, atau `aplikasi`).
    fn catat(&self, sumber: &'static str, tingkat: &'static str, teks: &str) {
        kunci(&self.log).tambah(sumber, tingkat, teks);
    }

    /// Baris log sesudah `waktu` (milidetik Unix), atau semua bila `None`.
    #[must_use]
    pub fn log_sejak(&self, waktu: Option<u64>) -> Vec<BarisLog> {
        kunci(&self.log).sejak(waktu)
    }

    /// Menyalakan node regtest di `folder`, menyambung ke seed resmi bawaan regtest.
    ///
    /// # Errors
    ///
    /// `"sudah-menyala"` bila node sudah berjalan.
    pub fn nyalakan_node(self: &Arc<Self>, folder: PathBuf) -> Result<(), String> {
        let mut slot = kunci(&self.node);
        if slot.is_some() {
            return Err("sudah-menyala".to_owned());
        }
        *kunci(&self.folder) = folder.clone();
        kunci(&self.pantau).galat = None;
        self.node_rekan.store(0, Ordering::Relaxed);
        self.node_aktif_tracing.store(true, Ordering::Relaxed);
        let config = NodeConfig {
            network: Network::Regtest,
            datadir: folder,
            // Tetap (bukan 0/bebas) supaya mulai_tambang tahu alamatnya tanpa perlu membaca stdout.
            rpc_port: 28801,
            p2p_port: 0,
            p2p_bind: std::net::IpAddr::V4(std::net::Ipv4Addr::LOCALHOST),
            public: Vec::new(),
            p2p_ws_port: None,
            connect: Vec::new(),
            official_seeds: true,
        };
        let (tx, rx) = oneshot::channel();
        let mesin = Arc::clone(self);
        let gagang = thread::spawn(move || {
            let hasil = daemon::run_cancellable(&config, rx);
            if let Err(ref error) = hasil {
                kunci(&mesin.pantau).galat = Some(error.to_string());
                mesin.catat("aplikasi", "galat", &format!("node berhenti: {error}"));
            }
            mesin.node_aktif_tracing.store(false, Ordering::Relaxed);
            hasil
        });
        *slot = Some(NodeBerjalan {
            stop: Some(tx),
            gagang,
        });
        self.catat("aplikasi", "info", "node dinyalakan (--seed-resmi)");
        self.mulai_pemantau();
        Ok(())
    }

    /// Utas pemantau: tinggi lokal setiap 2 detik, tinggi jaringan setiap 15 detik, selama node ini masih
    /// menjadi node yang sedang berjalan (berhenti sendiri begitu node diganti/dihentikan).
    fn mulai_pemantau(self: &Arc<Self>) {
        let mesin = Arc::clone(self);
        thread::spawn(move || {
            let lokal = Rpc::baru(RPC_LOKAL);
            let publik = Rpc::baru(RPC_PUBLIK);
            let mut publik_terakhir: Option<Instant> = None;
            loop {
                if kunci(&mesin.node).is_none() {
                    break;
                }
                let tinggi = lokal.as_ref().and_then(Rpc::tinggi);
                kunci(&mesin.pantau).tinggi_lokal = tinggi;
                if publik_terakhir.is_none_or(|t| t.elapsed() >= Duration::from_secs(15)) {
                    publik_terakhir = Some(Instant::now());
                    if let Some(j) = publik.as_ref().and_then(Rpc::tinggi) {
                        kunci(&mesin.pantau).tinggi_jaringan = Some(j);
                    }
                }
                thread::sleep(Duration::from_secs(2));
            }
        });
    }

    /// Menghentikan node bersih (menunggu utasnya selesai, lalu penambang ikut berhenti). Tidak melakukan apa-apa
    /// bila node sudah mati.
    pub fn hentikan_node(&self) {
        self.hentikan_tambang();
        let berjalan = kunci(&self.node).take();
        if let Some(mut berjalan) = berjalan {
            if let Some(stop) = berjalan.stop.take() {
                let _ = stop.send(());
            }
            let _ = berjalan.gagang.join();
        }
        self.node_aktif_tracing.store(false, Ordering::Relaxed);
        let mut pantau = kunci(&self.pantau);
        pantau.tinggi_lokal = None;
        drop(pantau);
        self.node_rekan.store(0, Ordering::Relaxed);
        self.catat("aplikasi", "info", "node dihentikan");
    }

    /// Keadaan node sekarang.
    #[must_use]
    pub fn keadaan_node(&self) -> KeadaanNode {
        let menyala = kunci(&self.node).is_some();
        let pantau = kunci(&self.pantau);
        let rekan = self.node_rekan.load(Ordering::Relaxed);
        let status = if pantau.galat.is_some() {
            "galat"
        } else if !menyala {
            "mati"
        } else if pantau.tinggi_lokal.is_none() {
            "menyala"
        } else if rekan == 0 {
            "menyambung"
        } else {
            match pantau.tinggi_jaringan {
                Some(jaringan) if pantau.tinggi_lokal.is_some_and(|lokal| lokal >= jaringan) => "sinkron",
                _ => "mengejar",
            }
        };
        KeadaanNode {
            status,
            tinggi_lokal: pantau.tinggi_lokal,
            tinggi_jaringan: pantau.tinggi_jaringan,
            rekan,
            folder_data: kunci(&self.folder).display().to_string(),
            pesan_galat: pantau.galat.clone(),
        }
    }

    /// Mulai menambang ke `alamat` dengan jeda `jeda` detik; hanya bila node sinkron (pola sama dengan desktop).
    ///
    /// # Errors
    ///
    /// `"jeda-tidak-sah"` bila bukan 60/120/300; `"alamat-tidak-sah"` bila alamat bukan alamat regtest yang sah;
    /// `"node-belum-sinkron"` bila node belum sinkron; `"sudah-menambang"` bila penambang sudah berjalan.
    pub fn mulai_tambang(self: &Arc<Self>, alamat: &str, jeda: u64) -> Result<(), String> {
        if !JEDA_SAH.contains(&jeda) {
            return self.tolak_tambang("jeda-tidak-sah");
        }
        if kunci(&self.tambang).status != "berhenti" {
            return Err("sudah-menambang".to_owned());
        }
        let (kind, payload) =
            decode_address(Network::Regtest, alamat).map_err(|_| "alamat-tidak-sah".to_owned())?;
        if self.keadaan_node().status != "sinkron" {
            return self.tolak_tambang("node-belum-sinkron");
        }
        let payout_kind = KindNumber::new(kind);
        let payout_payload = Hex32::new(payload);
        let id = self.putaran.fetch_add(1, Ordering::SeqCst).saturating_add(1);
        {
            let mut t = kunci(&self.tambang);
            t.status = "menambang";
            t.alamat = Some(alamat.trim().to_owned());
            t.jeda = jeda;
            t.sisa = None;
            t.blok_sesi = 0;
            t.galat = None;
        }
        self.catat("aplikasi", "info", &format!("menambang: satu blok setiap {jeda} detik"));
        let stop = Arc::new(AtomicBool::new(false));
        let stop_utas = Arc::clone(&stop);
        let mesin = Arc::clone(self);
        let gagang = thread::spawn(move || mesin.putar_tambang(id, payout_kind, payout_payload, jeda, &stop_utas));
        *kunci(&self.tambang_proses) = Some(TambangBerjalan { stop, gagang });
        Ok(())
    }

    fn tolak_tambang(&self, kode: &str) -> Result<(), String> {
        kunci(&self.tambang).galat = Some(kode.to_owned());
        Err(kode.to_owned())
    }

    fn masih(&self, id: u64) -> bool {
        self.putaran.load(Ordering::SeqCst) == id
    }

    /// Utas penambang: satu blok lewat `Miner::run_cancellable`, lalu jeda, sampai penambangan dihentikan.
    fn putar_tambang(
        self: Arc<Self>,
        id: u64,
        payout_kind: KindNumber,
        payout_payload: Hex32,
        jeda: u64,
        stop: &Arc<AtomicBool>,
    ) {
        while self.masih(id) {
            {
                let mut t = kunci(&self.tambang);
                t.status = "menambang";
                t.sisa = None;
            }
            let mesin_round = Arc::clone(&self);
            let hasil = Miner::connect(RPC_LOKAL, payout_kind, payout_payload, ATTEMPTS_PER_TEMPLATE).and_then(
                |miner| {
                    miner.run_cancellable(1, stop, |round| {
                        // `on_round` memberi `&Round`; `height`/`block_id` di-clone eksplisit (bukan dibiarkan
                        // match ergonomics mengikatnya sebagai referensi) supaya tipe cocok dengan field `BlokDitemukan`
                        // (`u64`/`Option<Hex32>` bernilai, bukan `&u64`/`&Option<Hex32>`).
                        if let Round::Accepted { height, block_id, .. } = round {
                            let height = *height;
                            let block_id = block_id.clone();
                            let mut t = kunci(&mesin_round.tambang);
                            t.blok_sesi = t.blok_sesi.saturating_add(1);
                            t.blok.insert(
                                0,
                                BlokDitemukan {
                                    tinggi: height,
                                    id_blok: block_id.map(String::from).unwrap_or_default(),
                                    waktu: sekarang_ms(),
                                },
                            );
                            t.blok.truncate(MAKS_BLOK);
                            drop(t);
                            mesin_round.catat(
                                "penambang",
                                "info",
                                &format!("blok diterima: tinggi {height}"),
                            );
                        }
                    })
                },
            );
            if let Err(error) = hasil {
                let pesan = error.to_string();
                self.catat("aplikasi", "galat", &format!("penambang berhenti: {pesan}"));
                let mut t = kunci(&self.tambang);
                t.galat = Some(pesan);
                t.status = "berhenti";
                drop(t);
                self.putaran.fetch_add(1, Ordering::SeqCst);
                return;
            }
            let mulai = Instant::now();
            while self.masih(id) {
                let lewat = mulai.elapsed().as_secs();
                if lewat >= jeda {
                    break;
                }
                {
                    let mut t = kunci(&self.tambang);
                    t.status = "menunggu";
                    t.sisa = Some(jeda.saturating_sub(lewat));
                }
                thread::sleep(Duration::from_millis(200));
            }
        }
    }

    /// Menghentikan penambangan (menunggu putaran yang sedang berjalan selesai). Tidak melakukan apa-apa bila
    /// penambang sudah berhenti.
    pub fn hentikan_tambang(&self) {
        self.putaran.fetch_add(1, Ordering::SeqCst);
        let berjalan = kunci(&self.tambang_proses).take();
        if let Some(berjalan) = berjalan {
            berjalan.stop.store(true, Ordering::Relaxed);
            let _ = berjalan.gagang.join();
        }
        let mut t = kunci(&self.tambang);
        if t.status != "berhenti" {
            t.status = "berhenti";
            t.sisa = None;
            drop(t);
            self.catat("aplikasi", "info", "menambang dihentikan");
        }
    }

    /// Keadaan penambang sekarang.
    #[must_use]
    pub fn keadaan_tambang(&self) -> KeadaanTambang {
        let t = kunci(&self.tambang);
        KeadaanTambang {
            status: t.status,
            alamat: t.alamat.clone(),
            jeda_detik: t.jeda,
            sisa_jeda_detik: t.sisa,
            blok_sesi_ini: t.blok_sesi,
            blok_terakhir: t.blok.clone(),
            pesan_galat: t.galat.clone(),
        }
    }

    /// Pengaturan dari folder data, atau bawaan bila belum ada atau rusak. `folder` dipakai langsung tanpa
    /// menyalakan node (tombol "muat pengaturan" dipanggil sebelum node nyala).
    #[must_use]
    pub fn muat_pengaturan(&self, folder: &Path) -> Pengaturan {
        std::fs::read_to_string(folder.join(BERKAS_PENGATURAN))
            .map(|t| Pengaturan::dari_json(&t))
            .unwrap_or_default()
    }

    /// Menyimpan pengaturan yang sudah dirapikan ke folder data (berkas sementara lalu ganti nama).
    ///
    /// # Errors
    ///
    /// Keterangan bila berkas tidak bisa ditulis.
    pub fn simpan_pengaturan(&self, folder: &Path, pengaturan: Pengaturan) -> Result<(), String> {
        let rapi = pengaturan.rapikan();
        let teks = serde_json::to_string_pretty(&rapi).map_err(|e| e.to_string())?;
        std::fs::create_dir_all(folder).map_err(|e| e.to_string())?;
        let akhir = folder.join(BERKAS_PENGATURAN);
        let sementara = folder.join(format!("{BERKAS_PENGATURAN}.tmp"));
        std::fs::write(&sementara, teks).map_err(|e| e.to_string())?;
        std::fs::rename(&sementara, &akhir).map_err(|e| e.to_string())
    }
}

#[cfg(test)]
mod tests;
