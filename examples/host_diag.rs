//! Minimal VST3 host diagnostic: loads the Periodic Instruments bundle like a DAW would
//! and exercises the state save/restore + editor paths that FL Studio hits on load.

use std::sync::{Arc, Mutex};

use vst3_host::simple;

#[repr(C)]
struct ExceptionPointers {
    exception_record: *mut std::ffi::c_void,
    context_record: *mut std::ffi::c_void,
}

extern "system" {
    fn SetUnhandledExceptionFilter(
        filter: Option<unsafe extern "system" fn(*mut ExceptionPointers) -> i32>,
    ) -> *mut std::ffi::c_void;
}

unsafe extern "system" fn crash_handler(_info: *mut ExceptionPointers) -> i32 {
    eprintln!("[diag] ===== UNHANDLED EXCEPTION - backtrace: =====");
    let bt = backtrace::Backtrace::new();
    eprintln!("{:?}", bt);
    eprintln!("[diag] ===== end backtrace =====");
    0 // EXCEPTION_CONTINUE_SEARCH - let WER handle it afterwards
}

fn install_crash_handler() {
    unsafe {
        SetUnhandledExceptionFilter(Some(crash_handler));
    }
}

fn main() -> anyhow::Result<()> {
    install_crash_handler();
    let path = std::env::args()
        .nth(1)
        .unwrap_or_else(|| "target/release/Periodic Instruments.vst3".to_string());

    println!("[diag] loading plugin from {}", path);
    let mut plugin = simple::load_plugin(&path)?;
    println!(
        "[diag] loaded: {} by {}",
        plugin.info().name,
        plugin.info().vendor
    );

    let params = plugin.get_parameters()?;
    println!("[diag] {} parameters", params.len());

    println!("[diag] has_editor: {}", plugin.has_editor());

    // --- State save/restore (the "loading its settings" path) ---
    println!("[diag] save_state...");
    let state = plugin.save_state()?;
    println!("[diag] save_state OK: {} bytes", state.len());

    if let Some(first) = params.first() {
        println!("[diag] perturb param {} then load_state...", first.id);
        plugin.set_parameter(first.id, 0.25)?;
    }
    println!("[diag] load_state...");
    plugin.load_state(&state)?;
    println!("[diag] load_state OK");

    // --- Processing path ---
    println!("[diag] reconfigure 44100/256");
    plugin.reconfigure(44100.0, 256)?;
    println!("[diag] start_processing");
    plugin.start_processing()?;
    let mut buffers = plugin.create_bus_audio_buffers(256)?;
    println!("[diag] process_bus_audio");
    plugin.process_bus_audio(&mut buffers)?;
    println!("[diag] stop_processing");
    plugin.stop_processing()?;

    // --- EDITOR path (FL opens the plugin window on load) ---
    if std::env::var("DIAG_NO_EDITOR").is_ok() {
        println!("[diag] editor test skipped (DIAG_NO_EDITOR)");
        drop(plugin);
        println!("[diag] ALL OK - no crash");
        return Ok(());
    }
    println!("[diag] === opening editor window ===");
    let shared = Arc::new(Mutex::new(plugin));
    let mut window = vst3_host::PluginWindow::new(shared.clone());
    println!("[diag] PluginWindow::open (creates native window + embeds editor)...");
    window.open()?;
    println!("[diag] editor opened OK, is_open={}", window.is_open());

    // Service the event loop briefly so the editor draws
    println!("[diag] servicing platform events...");
    for _ in 0..50 {
        window.service_platform_events()?;
        std::thread::sleep(std::time::Duration::from_millis(10));
    }
    println!("[diag] events serviced OK");

    // Optional: keep the window open so a screenshot can be taken
    if let Ok(hold) = std::env::var("DIAG_HOLD_SECS") {
        let secs: u64 = hold.parse().unwrap_or(10);
        println!("[diag] holding editor window for {}s...", secs);
        for _ in 0..(secs * 100) {
            window.service_platform_events()?;
            std::thread::sleep(std::time::Duration::from_millis(10));
        }
        println!("[diag] hold done");
    }

    println!("[diag] closing editor window...");
    window.close();
    drop(window);
    println!("[diag] editor closed OK");

    println!("[diag] ALL OK - no crash");
    Ok(())
}
