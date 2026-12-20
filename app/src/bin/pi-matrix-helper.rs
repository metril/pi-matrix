//! Root helper: serves the fixed privileged verbs of `pi_matrix::helper` on a Unix socket
//! (`PI_MATRIX_HELPER`, default /run/pi-matrix/helper.sock, mode 0660, group `pi-matrix`).
//! Runs from the OS image only, never from `/data/app`.

use pi_matrix::helper::{serve, DEFAULT_SOCK};
use pi_matrix::system::OsPaths;
use std::os::unix::net::UnixListener;
use std::path::PathBuf;

fn main() {
    let sock =
        PathBuf::from(std::env::var_os("PI_MATRIX_HELPER").unwrap_or_else(|| DEFAULT_SOCK.into()));
    if let Some(d) = sock.parent() {
        let _ = std::fs::create_dir_all(d);
    }
    let _ = std::fs::remove_file(&sock);
    let l = match UnixListener::bind(&sock) {
        Ok(l) => l,
        Err(e) => {
            eprintln!("pi-matrix-helper: {}: {e}", sock.display());
            std::process::exit(1);
        }
    };
    // Group first: the socket is never reachable by anyone else, even briefly.
    if let Err(e) = pi_matrix::privs::share_socket(&sock, "pi-matrix") {
        eprintln!("pi-matrix-helper: {e}");
        std::process::exit(1);
    }
    pi_matrix::watchdog::notify("READY=1");
    serve(l, OsPaths::from_env());
}
