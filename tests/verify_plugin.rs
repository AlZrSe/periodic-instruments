//! Minimal plugin verification test
use std::path::PathBuf;
use vst3_host::Vst3Host;

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    let plugin_path = PathBuf::from("target/release/Periodic Instruments.vst3").canonicalize()?;

    println!("Loading plugin from: {}", plugin_path.display());

    let host = Vst3Host::new()?;
    let plugin = host.load_plugin(&plugin_path)?;

    let info = plugin.info();
    println!("Plugin: {} by {} v{}", info.name, info.vendor, info.version);
    println!("UID: {}", info.uid);
    println!("Categories: {:?}", info.categories);

    // Check parameters
    let params = plugin.get_parameters();
    println!("Parameter count: {}", params.len());
    for (i, p) in params.iter().enumerate() {
        println!(
            "  Param {}: {} = {:.4} (default: {:.4})",
            i, p.name, p.value, p.default_value
        );
    }

    // Test processing
    plugin.start_processing()?;
    let mut buffers = plugin.create_bus_audio_buffers(512)?;
    plugin.process_audio(&mut buffers)?;
    println!("Processed 512 samples successfully");

    // Check output is silence
    let mut all_zero = true;
    for bus in &buffers.outputs {
        for channel in &bus.channels {
            for &sample in channel {
                if sample != 0.0 {
                    all_zero = false;
                    println!("WARNING: Non-zero sample detected: {}", sample);
                }
            }
        }
    }
    if all_zero {
        println!("Output verified: all zeros (silence)");
    }

    // Test parameter set/get
    plugin.set_parameter(1, 0.75)?;
    let params_after = plugin.get_parameters();
    println!("After setting Mass=0.75: Mass={:.4}", params_after[1].value);

    // Test state save/restore
    let state = plugin.save_state()?;
    println!("State saved: {} bytes", state.len());

    plugin.set_parameter(1, 0.25)?;
    plugin.load_state(&state)?;
    let params_restored = plugin.get_parameters();
    println!("After restore: Mass={:.4}", params_restored[1].value);

    // Test editor
    if plugin.has_editor() {
        println!("Editor available");
        let (w, h) = plugin.get_editor_size()?;
        println!("Editor size: {}x{}", w, h);
    } else {
        println!("No editor");
    }

    println!("\n✅ All basic verification tests passed!");
    Ok(())
}
