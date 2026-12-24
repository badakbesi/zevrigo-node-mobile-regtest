//! Build script aplikasi Zevrigo Node Mobile Regtest: Tauri membaca `tauri.conf.json` dan menyiapkan ikon.
//!
//! Android (RENCANA_NODE_MOBILE.md, 22 Des 2026): randomx-rs (vendor/randomx-rs/build.rs) menghubungkan ke
//! `libc++_shared.so` saat target Android (bukan `libstdc++.so` yang tidak ada di Android). Tapi Android TIDAK
//! menyediakan `libc++_shared.so` secara bawaan di sistem (beda dari Linux desktop) -- pustaka itu harus ikut
//! DIPAKETKAN ke dalam APK sendiri, disalin dari NDK ke `jniLibs/<abi>/` supaya linker runtime Android
//! menemukannya (tanpa ini, APK sukses dibangun tapi CRASH saat start: dlopen gagal cari simbol typeinfo seperti
//! `_ZTISt9bad_alloc`, lihat PELAJARAN_SKRIP_QUICK.md).

use std::env;
use std::fs;
use std::path::PathBuf;

fn main() {
    if env::var("CARGO_CFG_TARGET_OS").as_deref() == Ok("android") {
        salin_libcxx_shared();
    }
    tauri_build::build();
}

/// Menyalin `libc++_shared.so` dari NDK ke `gen/android/app/src/main/jniLibs/<abi>/` untuk ABI yang sedang
/// dibangun. Tanpa ini, APK Android crash saat start (lihat modul ini).
fn salin_libcxx_shared() {
    let Ok(ndk) = env::var("ANDROID_NDK_HOME")
        .or_else(|_| env::var("NDK_HOME"))
        .or_else(|_| env::var("ANDROID_NDK_ROOT"))
    else {
        println!("cargo:warning=NDK_HOME/ANDROID_NDK_HOME tidak diset -- libc++_shared.so tidak disalin, APK Android akan crash saat start");
        return;
    };
    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let (abi, triple) = match target_arch.as_str() {
        "aarch64" => ("arm64-v8a", "aarch64-linux-android"),
        "arm" => ("armeabi-v7a", "arm-linux-androideabi"),
        "x86" => ("x86", "i686-linux-android"),
        "x86_64" => ("x86_64", "x86_64-linux-android"),
        other => {
            println!("cargo:warning=arsitektur Android tidak dikenal: {other}, libc++_shared.so tidak disalin");
            return;
        }
    };
    // Host prebuilt NDK: nama folder beda per OS tempat build.rs ini SENDIRI dijalankan (host), BUKAN tempat
    // Android ditarget -- ditemukan 23 Des 2026 saat build dari PC Windows langsung (bukan WSL/CI Ubuntu) gagal
    // cari linux-x86_64 yang tidak ada di NDK Windows (yang punya windows-x86_64).
    let host_prebuilt = match env::var("CARGO_CFG_TARGET_OS").unwrap_or_default().as_str() {
        _ if cfg!(target_os = "windows") => "windows-x86_64",
        _ if cfg!(target_os = "macos") => "darwin-x86_64",
        _ => "linux-x86_64",
    };
    let sumber = PathBuf::from(&ndk)
        .join(format!("toolchains/llvm/prebuilt/{host_prebuilt}/sysroot/usr/lib"))
        .join(triple)
        .join("libc++_shared.so");
    if !sumber.exists() {
        println!(
            "cargo:warning=libc++_shared.so tidak ditemukan di {} -- APK Android akan crash saat start",
            sumber.display()
        );
        return;
    }
    // 24 Des 2026: `tauri android build` membuat `jniLibs/<abi>/libc++_shared.so` sebagai symlink ke berkas
    // NDK yang SAMA dengan `sumber`. `fs::copy` ke symlink itu memotong berkas sumber menjadi 0 byte, lalu
    // APK rilis mengemas pustaka 0 byte dan crash saat dibuka di HP maupun BlueStacks. Tolak sumber yang
    // bukan ELF/0 byte supaya NDK yang rusak tidak pernah diam-diam masuk ke APK.
    if !elf_sah(&sumber) {
        panic!(
            "libc++_shared.so tidak sah (0 byte atau bukan ELF) di {} -- perbaiki/pasang ulang NDK sebelum build Android",
            sumber.display()
        );
    }
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let tujuan_folder = manifest_dir.join("gen/android/app/src/main/jniLibs").join(abi);
    if let Err(error) = fs::create_dir_all(&tujuan_folder) {
        println!("cargo:warning=gagal membuat folder {}: {error}", tujuan_folder.display());
        return;
    }
    let tujuan = tujuan_folder.join("libc++_shared.so");
    if tujuan.exists() && sama_file(&sumber, &tujuan) {
        println!(
            "cargo:warning=libc++_shared.so sudah tertaut ke NDK yang sama di {} (tidak disalin)",
            tujuan.display()
        );
        return;
    }
    let sementara = tujuan.with_extension("so.sementara");
    if let Err(error) = fs::copy(&sumber, &sementara) {
        println!(
            "cargo:warning=gagal menyalin libc++_shared.so ke {}: {error}",
            sementara.display()
        );
        return;
    }
    if !elf_sah(&sementara) {
        let _ = fs::remove_file(&sementara);
        panic!(
            "salinan libc++_shared.so di {} rusak/0 byte -- APK tidak layak dirilis",
            sementara.display()
        );
    }
    if let Err(error) = fs::rename(&sementara, &tujuan) {
        let _ = fs::remove_file(&sementara);
        println!(
            "cargo:warning=gagal memindahkan libc++_shared.so ke {}: {error}",
            tujuan.display()
        );
        return;
    }
    println!(
        "cargo:warning=libc++_shared.so disalin ({}) ke {}",
        fs::metadata(&tujuan).map(|m| m.len()).unwrap_or_default(),
        tujuan.display()
    );
}

/// Benar hanya bila `path` adalah berkas ELF tidak kosong (minimal magic 4 byte).
fn elf_sah(path: &std::path::Path) -> bool {
    use std::io::Read as _;

    let Ok(meta) = fs::metadata(path) else {
        return false;
    };
    if meta.len() < 4 {
        return false;
    }
    let Ok(mut berkas) = fs::File::open(path) else {
        return false;
    };
    let mut magic = [0_u8; 4];
    berkas.read_exact(&mut magic).is_ok() && magic == [0x7f, b'E', b'L', b'F']
}

/// Benar bila dua path merujuk ke berkas/inode yang sama (termasuk lewat symlink).
fn sama_file(a: &std::path::Path, b: &std::path::Path) -> bool {
    match (fs::canonicalize(a), fs::canonicalize(b)) {
        (Ok(ca), Ok(cb)) => ca == cb,
        _ => false,
    }
}
