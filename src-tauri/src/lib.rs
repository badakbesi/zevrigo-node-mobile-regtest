//! Zevrigo Node Mobile Regtest: node dan penambang berjalan LANGSUNG di CPU HP ini sendiri, sebagai library
//! lewat crate `mesin-mobile` (FFI, BUKAN sidecar proses terpisah -- Android tidak mendukung sidecar biner
//! eksternal dengan baik, lihat RENCANA_NODE_MOBILE.md dan Q335). Antarmuka React (`../src`) memanggil perintah
//! IPC di `perintah`. Folder data node ada di folder data aplikasi (`app.path().app_data_dir()`), atau di
//! `ZVRG_DATA` bila diatur (uji desktop tanpa HP, sama pola dengan zevrigo-node-desktop-regtest).
//!
//! Titik masuk Android adalah [`run`] (atribut `tauri::mobile_entry_point`); juga bisa dibangun untuk desktop
//! (uji tanpa HP, pola asal DEC-46 / zevrigo-node-vps-remote-regtest).
//!
//! 23 Des 2026: backend dan antarmuka disamakan dengan zevrigo-node-desktop-regtest (log tersimpan, pengaturan
//! tersimpan, jeda antar putaran tambang, tinggi/rekan jaringan) -- lihat `mesin-mobile` untuk adaptasinya.

#![forbid(unsafe_code)]

mod perintah;

use mesin_mobile::Mesin;
use tauri::Manager as _;

/// Menjalankan aplikasi. Menutup aplikasi TIDAK menghentikan node/penambang secara otomatis saat ini (beda dari
/// zevrigo-node-desktop-regtest yang punya jeda tutup rapi) -- di Android menutup app biasanya tidak mematikan
/// proses sepenuhnya (sistem bisa membekukan/mematikannya kapan saja), jadi perilaku ini akan ditinjau ulang
/// terpisah dari penyamaan tampilan ini.
///
/// # Errors
///
/// [`tauri::Error`] jika folder data aplikasi tidak ditemukan atau jendela dan WebView gagal dibuat.
pub fn try_run() -> Result<(), tauri::Error> {
    tauri::Builder::default()
        // Tautan dibuka hanya lewat perintah Rust `buka_tautan` (daftar tautan resmi, lihat perintah.rs); skrip
        // tautan JS plugin dimatikan (pola wallet MOD-15 dan desktop).
        .plugin(
            tauri_plugin_opener::Builder::new()
                .open_js_links_on_click(false)
                .build(),
        )
        .setup(|app| {
            app.manage(Mesin::baru());
            #[cfg(target_os = "android")]
            init_android_tls(app);
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            perintah::mode_aplikasi,
            perintah::info,
            perintah::muat_pengaturan,
            perintah::simpan_pengaturan,
            perintah::periksa_alamat,
            perintah::nyalakan_node,
            perintah::hentikan_node,
            perintah::keadaan_node,
            perintah::mulai_tambang,
            perintah::berhenti_tambang,
            perintah::keadaan_tambang,
            perintah::log_terbaru,
            perintah::buka_tautan,
        ])
        .run(tauri::generate_context!())
}

/// Titik masuk aplikasi Android (dan pemanggilan dari desktop tanpa kode keluar): galat dicatat ke stderr
/// (logcat di Android). Pola wallet MOD-15 dan zevrigo-node-vps-remote-regtest.
#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    if let Err(error) = try_run() {
        eprintln!("zevrigo-node-mobile: {error}");
    }
}

/// Menyiapkan rustls-platform-verifier dengan konteks Activity dari WebView utama, lewat JNI yang disediakan
/// Tauri -- WAJIB sebelum utas pemantau `mesin-mobile::Mesin::mulai_pemantau` mencoba HTTPS ke gerbang RPC
/// publik (`RPC_PUBLIK`), jika tidak utas itu panic "Expect rustls-platform-verifier to be initialized" (pola
/// sama persis zevrigo-wallet-regtest, TSK-M58; ditemukan 23 Des 2026 lewat logcat -- tinggi jaringan tidak
/// pernah terisi, tombol tambang terkunci selamanya karena status tidak pernah mencapai "sinkron").
/// Berjalan di utas Android; bila gagal, galat dicatat dan tinggi jaringan akan tetap kosong (status tetap
/// "menyambung"/"mengejar", tidak pernah "sinkron").
#[cfg(target_os = "android")]
fn init_android_tls(app: &tauri::App) {
    use tauri::Manager as _;

    let Some(window) = app.get_webview_window("main") else {
        eprintln!("zevrigo-node-mobile: jendela utama tidak ada; TLS Android tidak disiapkan");
        return;
    };
    let result = window.with_webview(|webview| {
        webview.jni_handle().exec(|env, activity, _webview| {
            let context = match env.new_local_ref(activity) {
                Ok(context) => context,
                Err(error) => {
                    eprintln!("zevrigo-node-mobile: konteks Android tidak didapat: {error}");
                    return;
                }
            };
            if let Err(error) = rustls_platform_verifier::android::init_with_env(env, context) {
                eprintln!("zevrigo-node-mobile: TLS Android gagal disiapkan: {error}");
            }
        });
    });
    if let Err(error) = result {
        eprintln!("zevrigo-node-mobile: WebView utama tidak bisa dipakai untuk TLS Android: {error}");
    }
}
