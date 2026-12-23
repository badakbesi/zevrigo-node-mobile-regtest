use std::sync::atomic::{AtomicU16, Ordering};
use std::time::{Duration, Instant};

use super::Mesin;
use zevrigo_primitives::{Network, OutputKind};
use zevrigo_wallet_core::encode_address;

/// Folder temp unik per uji (hindari tabrakan kalau uji jalan paralel).
fn folder_uji() -> std::path::PathBuf {
    static URUT: AtomicU16 = AtomicU16::new(0);
    let n = URUT.fetch_add(1, Ordering::Relaxed);
    std::env::temp_dir().join(format!("mesin-mobile-uji-{}-{n}", std::process::id()))
}

#[test]
fn mesin_baru_node_mati() {
    let mesin = Mesin::baru();
    assert_eq!(mesin.keadaan_node().status, "mati");
}

#[test]
fn nyalakan_lalu_hentikan_node() {
    let mesin = Mesin::baru();
    let folder = folder_uji();
    mesin.nyalakan_node(folder.clone()).expect("menyala pertama kali");
    assert_eq!(mesin.keadaan_node().status, "menyala");
    // Nyalakan dua kali tanpa dihentikan dulu harus ditolak.
    assert_eq!(
        mesin.nyalakan_node(folder.clone()),
        Err("sudah-menyala".to_owned())
    );
    mesin.hentikan_node();
    assert_eq!(mesin.keadaan_node().status, "mati");
    let _ = std::fs::remove_dir_all(&folder);
}

/// Node sendirian (tanpa rekan, tanpa internet) tidak pernah sampai "sinkron" (sama dengan gerbang `mesin`
/// desktop), jadi `mulai_tambang` harus ditolak dengan "node-belum-sinkron" -- bukan error lain seperti
/// "alamat-tidak-sah" yang bisa menutupi regresi di urutan pemeriksaan. Uji sungguhan yang benar-benar menambang
/// (butuh internet + jaringan demo) ada di `nyalakan_node_sinkron_lalu_tambang_dapat_blok`, diberi `#[ignore]`.
#[test]
fn tambang_ditolak_sebelum_node_sinkron() {
    let mesin = Mesin::baru();
    let folder = folder_uji();
    mesin.nyalakan_node(folder.clone()).expect("node menyala");
    let alamat = encode_address(Network::Regtest, OutputKind::SingleKey, &[7_u8; 32]);
    assert_eq!(
        mesin.mulai_tambang(&alamat, 120),
        Err("node-belum-sinkron".to_owned())
    );
    assert_eq!(mesin.keadaan_tambang().status, "berhenti");
    // Jeda tidak sah ditolak sebelum alamat/sinkron diperiksa.
    assert_eq!(
        mesin.mulai_tambang(&alamat, 61),
        Err("jeda-tidak-sah".to_owned())
    );
    // Alamat tidak sah ditolak tanpa pernah mengecek sinkron.
    assert_eq!(
        mesin.mulai_tambang("rzvrg1salah", 120),
        Err("alamat-tidak-sah".to_owned())
    );
    mesin.hentikan_node();
    let _ = std::fs::remove_dir_all(&folder);
}

/// Uji sungguhan (dijalankan manual dengan `--ignored`): node tersambung ke seed resmi regtest, menunggu sampai
/// sinkron dengan jaringan demo (butuh internet), lalu menambang satu blok lewat library call langsung
/// (`Miner::run_cancellable`, BUKAN sidecar proses seperti `mesin` desktop). Sudah pernah lulus manual di sesi
/// 21 Des 2026 sebelum gerbang sinkron ditambahkan (lihat RENCANA_NODE_MOBILE.md); gerbang sinkron sendiri
/// butuh koneksi nyata ke gerbang RPC publik, jadi tidak cocok dijalankan otomatis di CI.
#[test]
#[ignore = "butuh internet dan jaringan demo regtest nyata"]
fn nyalakan_node_sinkron_lalu_tambang_dapat_blok() {
    let mesin = Mesin::baru();
    let folder = folder_uji();
    mesin.nyalakan_node(folder.clone()).expect("node menyala");

    let mulai = Instant::now();
    while mesin.keadaan_node().status != "sinkron" && mulai.elapsed() < Duration::from_secs(120) {
        std::thread::sleep(Duration::from_millis(500));
    }
    let node = mesin.keadaan_node();
    assert_eq!(node.status, "sinkron", "node tidak sinkron dalam 2 menit: {node:?}");

    let alamat = encode_address(Network::Regtest, OutputKind::SingleKey, &[7_u8; 32]);
    mesin.mulai_tambang(&alamat, 60).expect("tambang mulai");
    assert_eq!(
        mesin.mulai_tambang(&alamat, 60),
        Err("sudah-menambang".to_owned())
    );

    let mulai = Instant::now();
    while mesin.keadaan_tambang().blok_sesi_ini == 0 && mulai.elapsed() < Duration::from_secs(300) {
        std::thread::sleep(Duration::from_millis(200));
    }
    let tambang = mesin.keadaan_tambang();
    assert!(tambang.blok_sesi_ini > 0, "tidak ada blok dalam 5 menit: {tambang:?}");

    mesin.hentikan_tambang();
    mesin.hentikan_node();
    let _ = std::fs::remove_dir_all(&folder);
}
