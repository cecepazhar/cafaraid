// Prevents additional console window on Windows in release, DO NOT REMOVE!!
#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
#![deny(
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::indexing_slicing,
    clippy::todo,
    clippy::unimplemented
)]
#![cfg_attr(
    test,
    allow(
        clippy::unwrap_used,
        clippy::expect_used,
        clippy::panic,
        clippy::indexing_slicing,
        clippy::todo,
        clippy::unimplemented
    )
)]

#[global_allocator]
static GLOBAL: mimalloc::MiMalloc = mimalloc::MiMalloc;

fn main() {
    let start = std::time::Instant::now();
    // WebKitGTK's DMA-BUF renderer makes the window flicker black or stay blank on many Linux
    // GPU/Wayland setups. Opt out unless the user has chosen otherwise.
    // Exception to `disallowed_methods`: this is the binary entry point, not library code.
    #[cfg(target_os = "linux")]
    #[allow(clippy::disallowed_methods)]
    if std::env::var_os("WEBKIT_DISABLE_DMABUF_RENDERER").is_none() {
        // SAFETY: first statement of `main`; no other thread exists yet to read the environment.
        unsafe { std::env::set_var("WEBKIT_DISABLE_DMABUF_RENDERER", "1") };
    }
    caf_app_lib::run_with_start(start);
}
