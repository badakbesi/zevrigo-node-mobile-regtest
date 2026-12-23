//! Program aplikasi Zevrigo Node Mobile Regtest (desktop, untuk uji tanpa HP). Isi aplikasi ada di pustaka
//! `zevrigo_node_mobile_lib`. Titik masuk Android sungguhan adalah `zevrigo_node_mobile_lib::run`.

#![forbid(unsafe_code)]
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]

use std::process::ExitCode;

fn main() -> ExitCode {
    match zevrigo_node_mobile_lib::try_run() {
        Ok(()) => ExitCode::SUCCESS,
        Err(error) => {
            eprintln!("zevrigo-node-mobile: {error}");
            ExitCode::FAILURE
        }
    }
}
