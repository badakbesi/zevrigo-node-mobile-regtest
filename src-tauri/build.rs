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
        tautkan_clang_builtins_android();
        pastikan_network_security_config();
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

/// Menautkan builtin compiler-rt Clang Android agar simbol seperti `__clear_cache` tersedia di linker API 23.
///
/// 24-25 Des 2026: `libzevrigo_node_mobile_lib.so` (RandomX) merujuk `__clear_cache` (cache-instruksi ARM).
/// Di NDK 30, `libc.so` API 37 mengekspor `__clear_cache`, tapi API 23 TIDAK. APK lama "4 ABI" yang dulu
/// dipakai juga UND; crashnya hanya muncul jelas saat diuji di BlueStacks (API modern). `build.rs` vendor
/// `randomx-rs` menambahkan `-lunwind -ldl` untuk Rust 1.99 + NDK 30, tapi tidak menautkan compiler-rt
/// builtins, sehingga simbol tetap UND. Tautkan arsip yang benar secara eksplisit (fail keras bila hilang).
fn tautkan_clang_builtins_android() {
    let Ok(ndk) = env::var("ANDROID_NDK_HOME")
        .or_else(|_| env::var("NDK_HOME"))
        .or_else(|_| env::var("ANDROID_NDK_ROOT"))
    else {
        panic!("NDK_HOME/ANDROID_NDK_HOME tidak diset -- compiler-rt builtins tidak bisa ditautkan untuk Android");
    };

    let target_arch = env::var("CARGO_CFG_TARGET_ARCH").unwrap_or_default();
    let arch = match target_arch.as_str() {
        "aarch64" => "aarch64",
        "arm" => "arm",
        "x86" => "i686",
        "x86_64" => "x86_64",
        other => panic!("arsitektur Android tidak dikenal untuk compiler-rt builtins: {other}"),
    };

    let host_prebuilt = match env::var("CARGO_CFG_TARGET_OS").unwrap_or_default().as_str() {
        _ if cfg!(target_os = "windows") => "windows-x86_64",
        _ if cfg!(target_os = "macos") => "darwin-x86_64",
        _ => "linux-x86_64",
    };

    let lib_dir = PathBuf::from(&ndk).join(format!("toolchains/llvm/prebuilt/{host_prebuilt}/lib/clang"));
    let mut kandidat: Vec<PathBuf> = fs::read_dir(&lib_dir)
        .ok()
        .into_iter()
        .flatten()
        .filter_map(Result::ok)
        .map(|e| e.path().join("lib/linux"))
        .flat_map(|d| {
            fs::read_dir(d)
                .ok()
                .into_iter()
                .flatten()
                .filter_map(Result::ok)
                .map(|e| e.path())
        })
        .filter(|p| {
            p.file_name()
                .and_then(|n| n.to_str())
                .map(|n| n.starts_with(&format!("libclang_rt.builtins-{arch}-android")))
                .unwrap_or(false)
                && p.extension().and_then(|x| x.to_str()) == Some("a")
        })
        .collect();
    kandidat.sort();
    let arsip = kandidat.pop().unwrap_or_else(|| {
        panic!(
            "libclang_rt.builtins-{arch}-android.a tidak ditemukan di {} -- butuh untuk __clear_cache/RandomX",
            lib_dir.display()
        )
    });

    println!("cargo:rustc-link-arg={}", arsip.display());
    println!("cargo:rerun-if-changed={}", arsip.display());
    println!(
        "cargo:warning=compiler-rt builtins ditautkan untuk Android ({arch}): {}",
        arsip.display()
    );
}

/// Pastikan AndroidManifest hasil `tauri android init` memasang `network_security_config`.
///
/// 24 Des 2026 (banding manifest wallet vs node-mobile): wallet memasang
/// `android:networkSecurityConfig="@xml/network_security_config"` sehingga unduhan CRL (http) untuk
/// verifikasi sertifikat TLS RPC publik diizinkan; node-mobile punya file XML-nya di `res/xml/` tapi
/// manifest proyek Android hasil `init` tidak merujuknya, sehingga `init` ulang / CI bisa membuang konfigurasi
/// itu dan RPC HTTPS bisa gagal ("Revoked"/TLS) pada Android baru. Diperbaiki saat build, bukan dengan
/// mengandalkan berkas `gen/android/` yang di-gitignore.
fn pastikan_network_security_config() {
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap_or_default());
    let manifest = manifest_dir.join("gen/android/app/src/main/AndroidManifest.xml");
    let Ok(isi) = fs::read_to_string(&manifest) else {
        println!(
            "cargo:warning=AndroidManifest.xml tidak ditemukan di {} (lewati penambalan networkSecurityConfig)",
            manifest.display()
        );
        return;
    };
    if isi.contains("android:networkSecurityConfig") {
        return;
    }
    let pola = "android:usesCleartextTraffic=\"${usesCleartextTraffic}\">";
    if !isi.contains(pola) {
        println!(
            "cargo:warning=pola application tidak ditemukan di {}; networkSecurityConfig tidak ditambahkan",
            manifest.display()
        );
        return;
    }
    let baru = isi.replacen(
        pola,
        "android:usesCleartextTraffic=\"${usesCleartextTraffic}\"\n        android:networkSecurityConfig=\"@xml/network_security_config\">",
        1,
    );
    if let Err(error) = fs::write(&manifest, baru) {
        println!(
            "cargo:warning=gagal menulis networkSecurityConfig ke {}: {error}",
            manifest.display()
        );
    } else {
        println!(
            "cargo:warning=networkSecurityConfig ditambahkan ke {}",
            manifest.display()
        );
    }
}
