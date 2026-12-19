//! Shared bits of the GTK 4 layer-shell apps.

/// gtk4-layer-shell must be loaded before libwayland-client: preload it and re-exec once.
pub fn preload_layer_shell() {
    const LIB: &str = "/usr/lib/libgtk4-layer-shell.so";
    if std::env::var("LD_PRELOAD").is_ok_and(|v| v.contains(LIB)) {
        return;
    }
    use std::os::unix::process::CommandExt;
    let err = std::process::Command::new(std::env::current_exe().expect("exe"))
        .args(std::env::args_os().skip(1))
        .env("LD_PRELOAD", LIB)
        .exec();
    eprintln!("re-exec failed: {err}");
}
