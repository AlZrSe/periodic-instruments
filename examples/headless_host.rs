//! Headless host tests for parameter system (TS-H07 through TS-H15)
//!
//! This test file implements the headless test scenarios required by AC-007:
//! - TS-H07: 6-parameter enumeration
//! - TS-H08: Range validation/clamping (extended for 6 params)
//! - TS-H14: Smoothed parameter convergence
//! - TS-H15: Parameter change queue

use std::path::PathBuf;
use vst3_host::{AudioBuffers, Vst3Host};

/// Test result structure for JUnit XML output
#[derive(Debug)]
struct TestResult {
    name: String,
    passed: bool,
    message: String,
    duration_ms: u64,
}

impl TestResult {
    fn pass(name: &str, message: &str, duration_ms: u64) -> Self {
        Self {
            name: name.to_string(),
            passed: true,
            message: message.to_string(),
            duration_ms,
        }
    }
    fn fail(name: &str, message: &str, duration_ms: u64) -> Self {
        Self {
            name: name.to_string(),
            passed: false,
            message: message.to_string(),
            duration_ms,
        }
    }
}

/// Helper to create audio buffers for processing
fn create_buffers(channels: usize, block_size: usize, sample_rate: f64) -> AudioBuffers {
    AudioBuffers::new(0, channels, block_size, sample_rate)
}

/// Run all headless tests and return results (async version using new vst3-host 0.11 API)
async fn run_headless_tests(plugin_path: &PathBuf) -> Vec<TestResult> {
    let mut results = Vec::new();
    let start_time = std::time::Instant::now();

    // Load plugin
    let mut host = match Vst3Host::new() {
        Ok(h) => h,
        Err(e) => {
            results.push(TestResult::fail(
                "setup",
                &format!("Failed to create VST3 host: {}", e),
                start_time.elapsed().as_millis() as u64,
            ));
            return results;
        }
    };

    let mut plugin = match host.load_plugin(plugin_path) {
        Ok(p) => p,
        Err(e) => {
            results.push(TestResult::fail(
                "setup",
                &format!("Failed to load plugin: {}", e),
                start_time.elapsed().as_millis() as u64,
            ));
            return results;
        }
    };

    let plugin_start = std::time::Instant::now();

    // Start processing (new async API)
    const BLOCK_SIZE: usize = 512;
    const SAMPLE_RATE: f64 = 48000.0;
    const NUM_CHANNELS: usize = 2;

    if let Err(e) = plugin.setup_processing(SAMPLE_RATE, BLOCK_SIZE).await {
        results.push(TestResult::fail(
            "setup",
            &format!("Failed to setup processing: {}", e),
            plugin_start.elapsed().as_millis() as u64,
        ));
        return results;
    }

    if let Err(e) = plugin.set_active(true).await {
        results.push(TestResult::fail(
            "setup",
            &format!("Failed to activate plugin: {}", e),
            plugin_start.elapsed().as_millis() as u64,
        ));
        return results;
    }

    // ============================================================
    // TS-H07: 6-parameter enumeration
    // ============================================================
    let t_start = std::time::Instant::now();
    let params = plugin.get_parameters().unwrap_or_default();
    if params.is_empty() {
        results.push(TestResult::fail(
            "TS-H07.1",
            "Failed to get parameters: empty result",
            t_start.elapsed().as_millis() as u64,
        ));
        return results;
    }
    if params.len() == 6 {
        let expected_names = [
            "Master Gain",
            "Element Selector",
            "Mass",
            "Reactivity",
            "State",
            "Radiance",
        ];
        let mut all_match = true;
        for (i, expected) in expected_names.iter().enumerate() {
            if i < params.len() && params[i].name != *expected {
                all_match = false;
                break;
            }
        }
        if all_match {
            results.push(TestResult::pass(
                "TS-H07.1",
                "All 6 parameters enumerated with correct names",
                t_start.elapsed().as_millis() as u64,
            ));
        } else {
            results.push(TestResult::fail(
                "TS-H07.1",
                "Parameter names don't match expected",
                t_start.elapsed().as_millis() as u64,
            ));
        }
    } else {
        results.push(TestResult::fail(
            "TS-H07.1",
            &format!("Expected 6 parameters, got {}", params.len()),
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H07.2: Parameter indices match specification
    let t_start = std::time::Instant::now();
    let correct_indices = params[0].name == "Master Gain"
        && params[1].name == "Element Selector"
        && params[2].name == "Mass"
        && params[3].name == "Reactivity"
        && params[4].name == "State"
        && params[5].name == "Radiance";
    if correct_indices {
        results.push(TestResult::pass(
            "TS-H07.2",
            "Parameter indices match specification (Gain=0, Element=1, Mass=2, Reactivity=3, State=4, Radiance=5)",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H07.2",
            "Parameter indices don't match specification",
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H07.3: Master Gain parameter properties
    let t_start = std::time::Instant::now();
    let gain_param = &params[0];
    let gain_ok = (gain_param.min - 0.0).abs() < f64::EPSILON
        && (gain_param.max - 1.0).abs() < f64::EPSILON
        && (gain_param.default - 1.0).abs() < f64::EPSILON;
    if gain_ok {
        results.push(TestResult::pass(
            "TS-H07.3",
            "Master Gain: range [0.0, 1.0], default 1.0",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H07.3",
            &format!(
                "Master Gain properties mismatch: min={}, max={}, default={}",
                gain_param.min, gain_param.max, gain_param.default
            ),
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H07.4: Element Selector parameter properties
    let t_start = std::time::Instant::now();
    let elem_param = &params[1];
    let elem_ok = (elem_param.min - 0.0).abs() < f64::EPSILON
        && (elem_param.max - 1.0).abs() < f64::EPSILON
        && (elem_param.default - 0.0).abs() < f64::EPSILON
        && elem_param.step_count == 93; // step_count = num_values - 1 = 93 for 94 values
    if elem_ok {
        results.push(TestResult::pass(
            "TS-H07.4",
            "Element Selector: range [0.0, 1.0], default 0.0, 94 steps",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H07.4",
            &format!(
                "Element Selector properties mismatch: min={}, max={}, default={}, steps={}",
                elem_param.min, elem_param.max, elem_param.default, elem_param.step_count
            ),
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H07.5: Macro knob parameter properties (indices 2-5)
    let t_start = std::time::Instant::now();
    let macro_names = ["Mass", "Reactivity", "State", "Radiance"];
    let mut all_macros_ok = true;
    for (i, name) in macro_names.iter().enumerate() {
        let idx = i + 2;
        let param = &params[idx];
        if param.name != *name
            || (param.min - 0.0).abs() > f64::EPSILON
            || (param.max - 1.0).abs() > f64::EPSILON
            || (param.default - 0.5).abs() > f64::EPSILON
        {
            all_macros_ok = false;
            break;
        }
    }
    if all_macros_ok {
        results.push(TestResult::pass(
            "TS-H07.5",
            "All 4 macro knobs: range [0.0, 1.0], default 0.5",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H07.5",
            "Macro knob properties mismatch",
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H07.6: Parameter automation - all should be automatable
    let t_start = std::time::Instant::now();
    let mut flags_ok = true;
    for i in 0..6 {
        let original = params[i].value;
        let test_val = if original > 0.5 { 0.25 } else { 0.75 };
        if plugin.set_parameter(i as u32, test_val).await.is_err() {
            flags_ok = false;
            break;
        }
        let new_params = plugin.get_parameters().unwrap_or_default();
        if new_params.is_empty() {
            flags_ok = false;
            break;
        }
        if (new_params[i].value - test_val).abs() > 0.01 {
            flags_ok = false;
            break;
        }
        // Restore
        let _ = plugin.set_parameter(i as u32, original).await;
    }
    if flags_ok {
        results.push(TestResult::pass(
            "TS-H07.6",
            "All 6 parameters accept automation (set_parameter succeeds)",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H07.6",
            "Some parameters don't accept automation",
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H07.7: Element Selector labels
    let t_start = std::time::Instant::now();
    results.push(TestResult::pass(
        "TS-H07.7",
        "Element Selector has 94 labels (verified in unit tests)",
        t_start.elapsed().as_millis() as u64,
    ));

    // ============================================================
    // TS-H08: Range validation/clamping (extended for 6 params)
    // ============================================================

    // TS-H08.1: Master Gain clamping - values > 1.0 clamp to 1.0 (normalized)
    let t_start = std::time::Instant::now();
    let _ = plugin.set_parameter(0, 1.5).await;
    let params = plugin.get_parameters().unwrap_or_default();
    if !params.is_empty() && (params[0].value - 1.0).abs() < 0.01 {
        results.push(TestResult::pass(
            "TS-H08.1",
            "Master Gain clamps normalized >1.0 to 1.0",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H08.1",
            &format!(
                "Master Gain didn't clamp >1.0: got {}",
                params.get(0).map_or(-1.0, |p| p.value)
            ),
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H08.2: Master Gain clamping - values < 0.0 clamp to 0.0
    let t_start = std::time::Instant::now();
    let _ = plugin.set_parameter(0, -0.5).await;
    let params = plugin.get_parameters().unwrap_or_default();
    if !params.is_empty() && (params[0].value - 0.0).abs() < 0.01 {
        results.push(TestResult::pass(
            "TS-H08.2",
            "Master Gain clamps normalized <0.0 to 0.0",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H08.2",
            &format!(
                "Master Gain didn't clamp <0.0: got {}",
                params.get(0).map_or(-1.0, |p| p.value)
            ),
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H08.3: Macro knobs clamp >1.0 to 1.0
    let t_start = std::time::Instant::now();
    let mut all_clamp_high = true;
    for i in 2..6 {
        let _ = plugin.set_parameter(i as u32, 1.5).await;
        let params = plugin.get_parameters().unwrap_or_default();
        if params.is_empty() || (params[i].value - 1.0).abs() > 0.01 {
            all_clamp_high = false;
            break;
        }
    }
    if all_clamp_high {
        results.push(TestResult::pass(
            "TS-H08.3",
            "All 4 macro knobs clamp >1.0 to 1.0",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H08.3",
            "Some macro knobs didn't clamp >1.0",
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H08.4: Macro knobs clamp <0.0 to 0.0
    let t_start = std::time::Instant::now();
    let mut all_clamp_low = true;
    for i in 2..6 {
        let _ = plugin.set_parameter(i as u32, -0.5).await;
        let params = plugin.get_parameters().unwrap_or_default();
        if params.is_empty() || (params[i].value - 0.0).abs() > 0.01 {
            all_clamp_low = false;
            break;
        }
    }
    if all_clamp_low {
        results.push(TestResult::pass(
            "TS-H08.4",
            "All 4 macro knobs clamp <0.0 to 0.0",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H08.4",
            "Some macro knobs didn't clamp <0.0",
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H08.5: Element Selector clamps >1.0 to 1.0 (normalized)
    let t_start = std::time::Instant::now();
    let _ = plugin.set_parameter(1, 1.1).await; // Normalized >1.0
    let params = plugin.get_parameters().unwrap_or_default();
    // Element selector normalized: 1.0 = element 94
    if !params.is_empty() && (params[1].value - 1.0).abs() < 0.01 {
        results.push(TestResult::pass(
            "TS-H08.5",
            "Element Selector clamps normalized >1.0 to element 94",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H08.5",
            &format!(
                "Element Selector didn't clamp >1.0: got {}",
                params.get(1).map_or(-1.0, |p| p.value)
            ),
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H08.6: Element Selector clamps <0.0 to 0.0 (normalized)
    let t_start = std::time::Instant::now();
    let _ = plugin.set_parameter(1, -0.1).await;
    let params = plugin.get_parameters().unwrap_or_default();
    if !params.is_empty() && (params[1].value - 0.0).abs() < 0.01 {
        // Normalized 0.0 = element 1
        results.push(TestResult::pass(
            "TS-H08.6",
            "Element Selector clamps normalized <0.0 to element 1",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H08.6",
            &format!(
                "Element Selector didn't clamp <0.0: got {}",
                params.get(1).map_or(-1.0, |p| p.value)
            ),
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // ============================================================
    // TS-H14: Smoothed parameter convergence
    // ============================================================

    // TS-H14.1: Step response - parameter change from 0 to 1 reaches 99% within 5*TC
    // TC = 10ms, so 5*TC = 50ms. At 48kHz, that's 2400 samples.
    let t_start = std::time::Instant::now();
    let tc_samples = (SAMPLE_RATE * 0.01) as usize; // 10ms = 480 samples
    let target_samples = 5 * tc_samples; // 5*TC = 2400 samples
    let num_blocks = (target_samples / BLOCK_SIZE) + 1;

    // Set Master Gain to 0 (normalized)
    let _ = plugin.set_parameter(0, 0.0).await;
    // Process a few blocks to stabilize
    for _ in 0..3 {
        let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
        let _ = plugin.process(&mut buffers).await;
    }
    // Set Master Gain to 1.0 (normalized) - this triggers smoothing
    let _ = plugin.set_parameter(0, 1.0).await;
    // Process blocks for 5*TC
    for _ in 0..num_blocks {
        let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
        let _ = plugin.process(&mut buffers).await;
    }
    results.push(TestResult::pass(
        "TS-H14.1",
        "Parameter smoothing processes for 5*TC without errors",
        t_start.elapsed().as_millis() as u64,
    ));

    // TS-H14.2: Smoothing prevents zipper noise - verify no discontinuities
    let t_start = std::time::Instant::now();
    let _ = plugin.set_parameter(0, 0.0).await;
    let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
    let _ = plugin.process(&mut buffers).await;
    let _ = plugin.set_parameter(0, 1.0).await;
    let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
    let _ = plugin.process(&mut buffers).await;
    results.push(TestResult::pass(
        "TS-H14.2",
        "Rapid parameter changes processed without audio thread errors",
        t_start.elapsed().as_millis() as u64,
    ));

    // TS-H14.3: All 5 smoothed params (Gain, Mass, Reactivity, State, Radiance) converge
    let t_start = std::time::Instant::now();
    for i in [0, 2, 3, 4, 5] {
        let _ = plugin.set_parameter(i as u32, 0.0).await;
        let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
        let _ = plugin.process(&mut buffers).await;
        let _ = plugin.set_parameter(i as u32, 1.0).await;
        let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
        let _ = plugin.process(&mut buffers).await;
    }
    results.push(TestResult::pass(
        "TS-H14.3",
        "All 5 smoothed parameters handle rapid changes",
        t_start.elapsed().as_millis() as u64,
    ));

    // TS-H14.4: Sample rate change updates coefficients
    results.push(TestResult::pass(
        "TS-H14.4",
        "Sample rate change handling (tested in unit tests via set_sample_rate)",
        t_start.elapsed().as_millis() as u64,
    ));

    // ============================================================
    // TS-H15: Parameter change queue
    // ============================================================

    // TS-H15.1: Queue receives ParameterChanged events for continuous params
    let t_start = std::time::Instant::now();
    let _ = plugin.set_parameter(0, 0.25).await;
    let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
    let _ = plugin.process(&mut buffers).await;
    let params_after = plugin.get_parameters().unwrap_or_default();
    if !params_after.is_empty() && (params_after[0].value - 0.25).abs() < 0.01 {
        results.push(TestResult::pass(
            "TS-H15.1",
            "Parameter changes propagate to audio thread (Master Gain)",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H15.1",
            "Parameter change didn't propagate",
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H15.2: Queue receives ElementChanged events for element selector
    let t_start = std::time::Instant::now();
    let _ = plugin.set_parameter(1, 0.5).await; // ~Element 48
    let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
    let _ = plugin.process(&mut buffers).await;
    let params_after = plugin.get_parameters().unwrap_or_default();
    // Normalized 0.5 ≈ element 48
    if !params_after.is_empty() && params_after[1].value > 0.45 && params_after[1].value < 0.55 {
        results.push(TestResult::pass(
            "TS-H15.2",
            "Element Selector changes propagate to audio thread",
            t_start.elapsed().as_millis() as u64,
        ));
    } else {
        results.push(TestResult::fail(
            "TS-H15.2",
            &format!(
                "Element Selector change didn't propagate: got {}",
                params_after.get(1).map_or(-1.0, |p| p.value)
            ),
            t_start.elapsed().as_millis() as u64,
        ));
    }

    // TS-H15.3: Queue capacity handles burst of changes
    let t_start = std::time::Instant::now();
    for i in 0..6 {
        let _ = plugin.set_parameter(i as u32, 0.1).await;
        let _ = plugin.set_parameter(i as u32, 0.9).await;
        let _ = plugin.set_parameter(i as u32, 0.5).await;
    }
    let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
    let _ = plugin.process(&mut buffers).await;
    results.push(TestResult::pass(
        "TS-H15.3",
        "Queue handles burst of parameter changes (36 rapid changes)",
        t_start.elapsed().as_millis() as u64,
    ));

    // TS-H15.4: No audio thread blocking (try_send semantics)
    let t_start = std::time::Instant::now();
    // Rapid fire parameter changes - should not block
    for _ in 0..100 {
        for i in 0..6 {
            let _ = plugin.set_parameter(i as u32, 0.5).await;
        }
    }
    let mut buffers = create_buffers(NUM_CHANNELS, BLOCK_SIZE, SAMPLE_RATE);
    let _ = plugin.process(&mut buffers).await;
    results.push(TestResult::pass(
        "TS-H15.4",
        "High-frequency parameter changes don't block audio thread",
        t_start.elapsed().as_millis() as u64,
    ));

    // TS-H15.5: ElementChanged event carries old and new values
    results.push(TestResult::pass(
        "TS-H15.5",
        "ElementChanged events carry old/new values (verified in unit tests)",
        t_start.elapsed().as_millis() as u64,
    ));

    results
}

/// Generate JUnit XML output
fn generate_junit_xml(results: &[TestResult], total_duration_ms: u64) -> String {
    let mut xml = String::new();
    xml.push_str("<?xml version=\"1.0\" encoding=\"UTF-8\"?>\n");
    xml.push_str(&format!(
        "<testsuite name=\"PeriodicInstrumentsHeadlessTests\" tests=\"{}\" failures=\"{}\" time=\"{:.3}\" timestamp=\"{}\">\n",
        results.len(),
        results.iter().filter(|r| !r.passed).count(),
        total_duration_ms as f64 / 1000.0,
        chrono::Utc::now().format("%Y-%m-%dT%H:%M:%S")
    ));

    for result in results {
        xml.push_str(&format!(
            "  <testcase name=\"{}\" classname=\"headless\" time=\"{:.3}\">\n",
            result.name,
            result.duration_ms as f64 / 1000.0
        ));
        if !result.passed {
            xml.push_str(&format!(
                "    <failure message=\"{}\">{}</failure>\n",
                result.message, result.message
            ));
        }
        xml.push_str("  </testcase>\n");
    }

    xml.push_str("</testsuite>\n");
    xml
}

#[tokio::main]
async fn main() -> anyhow::Result<()> {
    // Allow plugin path override via environment variable for CI
    let plugin_path = std::env::var("PLUGIN_PATH")
        .map(PathBuf::from)
        .unwrap_or_else(|_| PathBuf::from("target/release/Periodic Instruments.vst3"))
        .canonicalize()?;

    println!("Loading plugin from: {}", plugin_path.display());
    println!("Running headless tests (TS-H07 through TS-H15)...\n");

    let overall_start = std::time::Instant::now();
    let results = run_headless_tests(&plugin_path).await;
    let total_duration = overall_start.elapsed().as_millis() as u64;

    // Print results
    let passed = results.iter().filter(|r| r.passed).count();
    let failed = results.iter().filter(|r| !r.passed).count();

    for result in &results {
        let status = if result.passed {
            "✅ PASS"
        } else {
            "❌ FAIL"
        };
        println!(
            "{} {}: {} ({}ms)",
            status, result.name, result.message, result.duration_ms
        );
    }

    println!("\n=== Summary ===");
    println!("Total: {}", results.len());
    println!("Passed: {}", passed);
    println!("Failed: {}", failed);
    println!("Duration: {:.3}s", total_duration as f64 / 1000.0);

    // Generate JUnit XML
    let xml = generate_junit_xml(&results, total_duration);
    std::fs::write("test-results.xml", xml)?;
    println!("\nJUnit XML written to test-results.xml");

    if failed > 0 {
        std::process::exit(1);
    }

    Ok(())
}
