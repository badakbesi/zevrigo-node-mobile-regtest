//! Perintah IPC Tauri untuk antarmuka (kontrak `Backend` di src/lib/backend.ts). Pekerjaan node/tambang berjalan
//! di utas sendiri di dalam `mesin-mobile` (lihat crate itu) -- perintah di sini hanya meneruskan panggilan dan
//! menerjemahkan galat ke `String` untuk JSON.

use std::path::PathBuf;
use std::sync::Arc;

use mesin_mobile::{
    BarisLog, HasilPeriksaAlamat, KeadaanNode, KeadaanTambang, Mesin, Pengaturan,
    periksa_alamat as periksa,
};
use serde::Serialize;
use tauri::{Manager as _, State};
use tauri_plugin_opener::OpenerExt as _;

type Hasil<T> = Result<T, String>;

/// Tautan resmi yang boleh dibuka aplikasi di browser sistem (pola sama dengan `tautan_resmi` desktop).
fn tautan_resmi(url: &str) -> bool {
    url == "https://zevrigo.online/"
        || url.starts_with("https://zevrigo.online/unduh/")
        || url.starts_with("https://zevrigo.online/artikel/")
        || url == "https://zevrigo-regtest-explorer.zevrigo.online"
        || url.starts_with("https://zevrigo-regtest-explorer.zevrigo.online/")
        || url == "https://github.com/badakbesi/zevrigo-node-mobile-regtest/issues"
}

/// Folder data: `ZVRG_DATA` bila diatur (uji desktop tanpa HP), selain itu folder data aplikasi Android.
fn folder_data(app: &tauri::AppHandle) -> Hasil<PathBuf> {
    match std::env::var_os("ZVRG_DATA") {
        Some(folder) => Ok(PathBuf::from(folder)),
        None => app
            .path()
            .app_data_dir()
            .map_err(|e| format!("folder data tidak ditemukan: {e}")),
    }
}

/// Versi aplikasi dan node.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct InfoAplikasi {
    versi: String,
}

/// `mode_aplikasi`: `mobile` (node dan penambang di HP ini sendiri, lihat RENCANA_NODE_MOBILE.md). Berbeda dari
/// `desktop` (zevrigo-node-desktop-regtest, sidecar) dan `vps` (zevrigo-node-vps-remote-regtest, SSH jarak jauh).
#[tauri::command]
pub fn mode_aplikasi() -> &'static str {
    "mobile"
}

/// `info`.
#[tauri::command]
pub fn info() -> InfoAplikasi {
    InfoAplikasi {
        versi: env!("CARGO_PKG_VERSION").to_owned(),
    }
}

/// `muat_pengaturan`.
#[tauri::command]
pub async fn muat_pengaturan(app: tauri::AppHandle, state: State<'_, Arc<Mesin>>) -> Hasil<Pengaturan> {
    let folder = folder_data(&app)?;
    Ok(state.muat_pengaturan(&folder))
}

/// `simpan_pengaturan`.
#[tauri::command]
pub async fn simpan_pengaturan(
    app: tauri::AppHandle,
    state: State<'_, Arc<Mesin>>,
    pengaturan: Pengaturan,
) -> Hasil<()> {
    let folder = folder_data(&app)?;
    state.simpan_pengaturan(&folder, pengaturan)
}

/// `periksa_alamat`: hanya hasil sah atau alasan; payload tidak dikirim ke antarmuka.
#[tauri::command]
pub fn periksa_alamat(alamat: String) -> HasilPeriksaAlamat {
    periksa(&alamat)
}

/// `nyalakan_node`.
#[tauri::command]
pub async fn nyalakan_node(app: tauri::AppHandle, state: State<'_, Arc<Mesin>>) -> Hasil<()> {
    let mesin = Arc::clone(state.inner());
    let folder = folder_data(&app)?;
    tauri::async_runtime::spawn_blocking(move || mesin.nyalakan_node(folder))
        .await
        .map_err(|e| format!("pekerjaan berhenti tak terduga: {e}"))?
}

/// `hentikan_node` (penambang ikut dihentikan, menunggu utas node selesai bersih).
#[tauri::command]
pub async fn hentikan_node(state: State<'_, Arc<Mesin>>) -> Hasil<()> {
    let mesin = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || mesin.hentikan_node())
        .await
        .map_err(|e| format!("pekerjaan berhenti tak terduga: {e}"))
}

/// `keadaan_node`.
#[tauri::command]
pub async fn keadaan_node(state: State<'_, Arc<Mesin>>) -> Hasil<KeadaanNode> {
    Ok(state.keadaan_node())
}

/// `mulai_tambang`.
#[tauri::command]
pub async fn mulai_tambang(state: State<'_, Arc<Mesin>>, alamat: String, jeda: u64) -> Hasil<()> {
    let mesin = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || mesin.mulai_tambang(&alamat, jeda))
        .await
        .map_err(|e| format!("pekerjaan berhenti tak terduga: {e}"))?
}

/// `berhenti_tambang` (menunggu putaran tambang yang sedang berjalan selesai, lalu utasnya).
#[tauri::command]
pub async fn berhenti_tambang(state: State<'_, Arc<Mesin>>) -> Hasil<()> {
    let mesin = Arc::clone(state.inner());
    tauri::async_runtime::spawn_blocking(move || mesin.hentikan_tambang())
        .await
        .map_err(|e| format!("pekerjaan berhenti tak terduga: {e}"))
}

/// `keadaan_tambang`.
#[tauri::command]
pub async fn keadaan_tambang(state: State<'_, Arc<Mesin>>) -> Hasil<KeadaanTambang> {
    Ok(state.keadaan_tambang())
}

/// `log_terbaru`: baris sesudah waktu `sejak` (milidetik), atau semua.
#[tauri::command]
pub async fn log_terbaru(state: State<'_, Arc<Mesin>>, sejak: Option<u64>) -> Hasil<Vec<BarisLog>> {
    Ok(state.log_sejak(sejak))
}

/// `buka_tautan`: hanya tautan resmi ([`tautan_resmi`]) di browser sistem.
#[tauri::command]
pub async fn buka_tautan(app: tauri::AppHandle, url: String) -> Hasil<()> {
    if !tautan_resmi(&url) {
        return Err("tautan bukan tautan resmi Zevrigo".to_owned());
    }
    app.opener()
        .open_url(url.as_str(), None::<&str>)
        .map_err(|e| format!("browser tidak bisa dibuka: {e}"))
}
