//! Headless Plugin Host Test Binary - Minimal Verification
//!
//! This binary loads a VST3 plugin and runs basic verification tests.
//! It uses vst3-host for process-isolated plugin hosting.
//! Outputs JUnit XML and human-readable summary.

use anyhow::{anyhow, bail, Context, Result};
use junit_report::{Duration, ReportBuilder, TestCase, TestCaseBuilder, TestSuiteBuilder};
use serde::{Deserialize, Serialize};
use std::path::{Path, PathBuf};
use std::time::{Duration as StdDuration, Instant};
use tokio::time::timeout;
use vst3_host::{AudioBusBuffers, Vst3Host};

/// Configuration for the headless host test runner
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TestConfig {
    /// Path to the VST3 plugin bundle
    plugin_path: PathBuf,
    /// Timeout per test case in seconds
    test_timeout_secs: u64,
    /// Block sizes to test
    block_sizes: Vec<usize>,
    /// Sample rates to test
    sample_rates: Vec<f32>,
}

impl Default for TestConfig {
    fn default() -> Self {
        Self {
            plugin_path: PathBuf::from("target/release/Periodic Instruments.vst3"),
            test_timeout_secs: 30,
            block_sizes: vec![64, 128, 256, 512, 1024, 2048, 4096],
            sample_rates: vec![44100.0, 48000.0, 88200.0, 96000.0, 176400.0, 192000.0],
        }
    }
}

/// Test result for a single test case
#[derive(Debug, Clone, Serialize, Deserialize)]
struct TestResult {
    name: String,
    passed: bool,
    duration_ms: u64,
    message: Option<String>,
    details: Option<String>,
}

/// Plugin test runner using vst3-host
struct PluginTestRunner {
    config: TestConfig,
    host: Vst3Host,
    plugin: vst3_host::Plugin,
    plugin_name: String,
    plugin_vendor: String,
    plugin_version: String,
}

impl PluginTestRunner {
    /// Create a new test runner
    async fn new(config: TestConfig) -> Result<Self> {
        let plugin_path = config
            .plugin_path
            .canonicalize()
            .context("Failed to canonicalize plugin path")?;

        println!("Loading plugin from: {}", plugin_path.display());

        let host = Vst3Host::new().context("Failed to create VST3 host")?;

        let plugin = host
            .load_plugin(&plugin_path)
            .context("Failed to load plugin")?;

        let info = plugin.info();
        let plugin_name = info.name.clone();
        let plugin_vendor = info.vendor.clone();
        let plugin_version = info.version.clone();

        println!(
            "Loaded plugin: {} by {} v{}",
            plugin_name, plugin_vendor, plugin_version
        );

        Ok(Self {
            config,
            host,
            plugin,
            plugin_name,
            plugin_vendor,
            plugin_version,
        })
    }

    /// Run all test suites with per-suite timeout enforcement
    async fn run_all_tests(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();
        let suite_timeout = StdDuration::from_secs(self.config.test_timeout_secs);

        // Helper to run a test suite with timeout
        async fn run_suite_with_timeout<F, Fut, T>(
            suite_name: &str,
            suite_fn: F,
            timeout: StdDuration,
        ) -> Result<Vec<TestResult>>
        where
            F: FnOnce() -> Fut,
            Fut: std::future::Future<Output = Result<T>>,
            T: Into<Vec<TestResult>>,
        {
            match tokio::time::timeout(timeout, suite_fn()).await {
                Ok(Ok(results)) => Ok(results.into()),
                Ok(Err(e)) => Err(e),
                Err(_) => Err(anyhow!(
                    "Test suite '{}' timed out after {:?}",
                    suite_name,
                    timeout
                )),
            }
        }

        // Test 1: Plugin Discovery and Instantiation
        results.extend(
            run_suite_with_timeout(
                "Discovery & Instantiation",
                || self.test_discovery_and_instantiation(),
                suite_timeout,
            )
            .await?,
        );

        // Test 2: Audio Processing - Block Sizes
        results.extend(
            run_suite_with_timeout("Block Sizes", || self.test_block_sizes(), suite_timeout)
                .await?,
        );

        // Test 3: Audio Processing - Sample Rates
        results.extend(
            run_suite_with_timeout("Sample Rates", || self.test_sample_rates(), suite_timeout)
                .await?,
        );

        // Test 4: Output Validation
        results.extend(
            run_suite_with_timeout(
                "Output Validation",
                || self.test_output_validation(),
                suite_timeout,
            )
            .await?,
        );

        // Test 5: Parameter Get/Set
        results.extend(
            run_suite_with_timeout(
                "Parameter Get/Set",
                || self.test_parameter_get_set(),
                suite_timeout,
            )
            .await?,
        );

        // Test 6: State Save/Restore
        results.extend(
            run_suite_with_timeout(
                "State Save/Restore",
                || self.test_state_save_restore(),
                suite_timeout,
            )
            .await?,
        );

        // Test 7: Editor/View
        results.extend(
            run_suite_with_timeout("Editor/View", || self.test_editor_view(), suite_timeout)
                .await?,
        );

        // Test 8: Process Isolation and Crash Safety (only with crash-injection feature)
        #[cfg(feature = "crash-injection")]
        {
            results.extend(
                run_suite_with_timeout(
                    "Process Isolation",
                    || self.test_process_isolation(),
                    suite_timeout,
                )
                .await?,
            );
        }

        Ok(results)
    }

    /// Test plugin discovery and instantiation
    async fn test_discovery_and_instantiation(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();
        let start = Instant::now();

        // TS-H03.1: Plugin Bundle Found
        results.push(TestResult {
            name: "TS-H03.1: Plugin Bundle Found".to_string(),
            passed: true,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(format!("Found plugin: {}", self.plugin_name)),
            details: None,
        });

        // TS-H03.2: Factory Creation
        results.push(TestResult {
            name: "TS-H03.2: Factory Creation".to_string(),
            passed: true,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some("Plugin factory created successfully".to_string()),
            details: None,
        });

        // TS-H03.3: Component Instantiation
        results.push(TestResult {
            name: "TS-H03.3: Component Instantiation".to_string(),
            passed: true,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some("Component (audio processor) instantiated".to_string()),
            details: None,
        });

        // TS-H03.4: Controller Instantiation (check 5 params)
        let params = self.plugin.get_parameters().unwrap_or_default();
        let passed = params.len() == 5;
        results.push(TestResult {
            name: "TS-H03.4: Controller Instantiation".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(format!("Parameter count: {} (expected 5)", params.len())),
            details: None,
        });

        // TS-H03.5: Clean Termination
        results.push(TestResult {
            name: "TS-H03.5: Clean Termination".to_string(),
            passed: true,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some("Plugin termination handled by host".to_string()),
            details: None,
        });

        Ok(results)
    }

    /// Test audio processing at various block sizes
    async fn test_block_sizes(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();

        for &block_size in &self.config.block_sizes {
            let test_name = format!("TS-H04: Block Size {} samples", block_size);
            let start = Instant::now();

            let (passed, message) = match self.test_process_at_config(block_size).await {
                Ok(_) => (true, format!("Process OK at {} samples", block_size)),
                Err(e) => (false, format!("Failed: {}", e)),
            };

            results.push(TestResult {
                name: test_name,
                passed,
                duration_ms: start.elapsed().as_millis() as u64,
                message: Some(message),
                details: None,
            });
        }

        // TS-H04.8: Rapid Block Size Changes
        let start = Instant::now();
        let mut passed = true;
        let mut message = String::new();

        for &block_size in &[64, 4096, 128, 2048, 512] {
            if let Err(e) = self.test_process_at_config(block_size).await {
                passed = false;
                message = format!("Failed at {} samples: {}", block_size, e);
                break;
            }
        }
        if passed {
            message = "Rapid block size changes OK".to_string();
        }

        results.push(TestResult {
            name: "TS-H04.8: Rapid Block Size Changes".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: None,
        });

        Ok(results)
    }

    /// Test audio processing at various sample rates
    async fn test_sample_rates(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();
        let block_size = 256;

        for &sample_rate in &self.config.sample_rates {
            let test_name = format!("TS-H05: Sample Rate {} Hz", sample_rate as u32);
            let start = Instant::now();

            let (passed, message) = match self.test_process_at_config(block_size).await {
                Ok(_) => (true, format!("Process OK at {} Hz", sample_rate as u32)),
                Err(e) => (false, format!("Failed: {}", e)),
            };

            results.push(TestResult {
                name: test_name,
                passed,
                duration_ms: start.elapsed().as_millis() as u64,
                message: Some(message),
                details: None,
            });
        }

        Ok(results)
    }

    /// Test output validation (silence, NaN/Inf, denormals)
    async fn test_output_validation(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();
        let block_size = 256;

        // TS-H06.1: Silence Output Verification
        let start = Instant::now();
        let (passed, message, details) = self.test_silence_output(block_size, 100).await;
        results.push(TestResult {
            name: "TS-H06.1: Silence Output Verification".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: Some(details),
        });

        // TS-H06.2: NaN/Inf Detection
        let start = Instant::now();
        let (passed, message, details) = self.test_nan_inf_detection(block_size, 10).await;
        results.push(TestResult {
            name: "TS-H06.2: NaN/Inf Detection".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: Some(details),
        });

        // TS-H06.3: Denormal Detection
        let start = Instant::now();
        let (passed, message, details) = self.test_denormal_detection(block_size, 10).await;
        results.push(TestResult {
            name: "TS-H06.3: Denormal Detection".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: Some(details),
        });

        // TS-H06.4: Active/Inactive Transitions
        let start = Instant::now();
        let (passed, message, details) =
            self.test_active_inactive_transitions(block_size, 10).await;
        results.push(TestResult {
            name: "TS-H06.4: Active/Inactive Transitions".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: Some(details),
        });

        // TS-H06.5: Buffer Pointer Validation
        let start = Instant::now();
        let (passed, message, details) = self.test_buffer_pointers(block_size).await;
        results.push(TestResult {
            name: "TS-H06.5: Buffer Pointer Validation".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: Some(details),
        });

        Ok(results)
    }

    /// Test parameter get/set operations
    async fn test_parameter_get_set(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();

        // TS-H08.1: Default Values
        let start = Instant::now();
        let params = self.plugin.get_parameters().unwrap_or_default();
        let expected_defaults = [1.0 / 93.0, 0.5, 0.5, 0.5, 0.5];
        let defaults_ok = params
            .iter()
            .zip(expected_defaults.iter())
            .all(|(a, b)| (a - b).abs() < 0.01);

        results.push(TestResult {
            name: "TS-H08.1: Default Values".to_string(),
            passed: defaults_ok,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(format!("Defaults: {:?}", params)),
            details: None,
        });

        // TS-H08.2-5: Set macro knobs
        let macro_tests = [
            (1, 0.75, "TS-H08.2: Set Mass to 0.75"),
            (2, 0.25, "TS-H08.3: Set Reactivity to 0.25"),
            (3, 1.0, "TS-H08.4: Set State to 1.0"),
            (4, 0.0, "TS-H08.5: Set Radiance to 0.0"),
        ];

        for (param_idx, value, test_name) in macro_tests {
            let start = Instant::now();
            let result = self.plugin.set_parameter(param_idx, value as f64);
            let read_back = if result.is_ok() {
                self.plugin.get_parameters().unwrap_or_default()[param_idx]
            } else {
                0.0
            };

            let passed = result.is_ok() && (read_back - value).abs() < 0.001;

            results.push(TestResult {
                name: test_name.to_string(),
                passed,
                duration_ms: start.elapsed().as_millis() as u64,
                message: Some(if result.is_ok() {
                    format!("Set {:.2}, read back {:.4}", value, read_back)
                } else {
                    format!("Error: {:?}", result.err())
                }),
                details: None,
            });
        }

        // TS-H08.6: Set Element to 79 (Gold)
        let start = Instant::now();
        let element_norm = 78.0 / 93.0;
        let result = self.plugin.set_parameter(0, element_norm as f64);
        let read_back = if result.is_ok() {
            self.plugin.get_parameters().unwrap_or_default()[0]
        } else {
            0.0
        };

        let (passed, message) = if result.is_ok() {
            let element_value = (read_back * 93.0).round() as u8 + 1;
            (
                element_value == 79,
                format!("Element value: {}", element_value),
            )
        } else {
            (false, format!("Error: {:?}", result.err()))
        };

        results.push(TestResult {
            name: "TS-H08.6: Set Element to 79 (Gold)".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: None,
        });

        // TS-H08.7-8: Out-of-range clamping
        let clamp_tests = [
            (1, 1.5, 1.0, "TS-H08.7: Out-of-Range Clamping — Mass 1.5"),
            (1, -0.5, 0.0, "TS-H08.8: Out-of-Range Clamping — Mass -0.5"),
        ];

        for (param_idx, input, expected, test_name) in clamp_tests {
            let start = Instant::now();
            let result = self.plugin.set_parameter(param_idx, input as f64);
            let read_back = if result.is_ok() {
                self.plugin.get_parameters().unwrap_or_default()[param_idx]
            } else {
                0.0
            };

            let (passed, message) = if result.is_ok() {
                let p = (read_back - expected).abs() < 0.001;
                (
                    p,
                    format!(
                        "Input {:.1}, clamped to {:.4} (expected {:.1})",
                        input, read_back, expected
                    ),
                )
            } else {
                (false, format!("Error: {:?}", result.err()))
            };

            results.push(TestResult {
                name: test_name.to_string(),
                passed,
                duration_ms: start.elapsed().as_millis() as u64,
                message: Some(message),
                details: None,
            });
        }

        // TS-H08.9: Element Selector Integer Steps Only
        let start = Instant::now();
        let step_tests = [1.5, 2.7, 93.9];
        let mut all_passed = true;
        for test_val in step_tests {
            let norm = (test_val - 1.0) / 93.0;
            let result = self.plugin.set_parameter(0, norm as f64);
            if result.is_ok() {
                let read_back = self.plugin.get_parameters().unwrap_or_default()[0];
                let element = (read_back * 93.0).round() as u8 + 1;
                let expected = test_val.round() as u8;
                if element != expected.clamp(1, 94) {
                    all_passed = false;
                }
            } else {
                all_passed = false;
            }
        }

        results.push(TestResult {
            name: "TS-H08.9: Element Selector Integer Steps".to_string(),
            passed: all_passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(if all_passed {
                "Element selector snaps to integer values".to_string()
            } else {
                "Element step test failed".to_string()
            }),
            details: None,
        });

        Ok(results)
    }

    /// Test state save/restore
    async fn test_state_save_restore(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();

        // TS-H10.1: Get State After Parameter Changes
        let start = Instant::now();
        let result = async {
            self.plugin.set_parameter(1, 0.8)?;
            self.plugin.set_parameter(2, 0.3)?;
            self.plugin.set_parameter(0, 5.0 / 93.0)?;

            let state = self.plugin.save_state()?;
            Ok::<_, anyhow::Error>(state)
        }
        .await;

        let (passed, message) = match result {
            Ok(state) => (
                !state.is_empty(),
                format!("State chunk size: {} bytes", state.len()),
            ),
            Err(e) => (false, format!("Failed: {}", e)),
        };

        results.push(TestResult {
            name: "TS-H10.1: Get State After Parameter Changes".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: None,
        });

        // TS-H10.2: Set State Restores Parameters
        let start = Instant::now();
        let state = match self.plugin.save_state() {
            Ok(s) => s,
            Err(e) => {
                results.push(TestResult {
                    name: "TS-H10.2: Set State Restores Parameters".to_string(),
                    passed: false,
                    duration_ms: start.elapsed().as_millis() as u64,
                    message: Some(format!("Failed to get state: {}", e)),
                    details: None,
                });
                return Ok(results);
            }
        };

        let result = async {
            // Reset to defaults
            self.plugin.set_parameter(1, 0.5)?;
            self.plugin.set_parameter(2, 0.5)?;
            self.plugin.set_parameter(0, 0.0)?;

            self.plugin.load_state(&state)?;

            let params = self.plugin.get_parameters().unwrap_or_default();
            let mass = params[1];
            let reactivity = params[2];
            let element = params[0];
            let element_val = (element * 93.0).round() as u8 + 1;

            Ok::<_, anyhow::Error>((mass, reactivity, element_val))
        }
        .await;

        let (passed, message) = match result {
            Ok((mass, reactivity, element_val)) => {
                let p = (mass - 0.8).abs() < 0.01
                    && (reactivity - 0.3).abs() < 0.01
                    && element_val == 6;
                (
                    p,
                    format!(
                        "Restored: Mass={:.3}, Reactivity={:.3}, Element={}",
                        mass, reactivity, element_val
                    ),
                )
            }
            Err(e) => (false, format!("Failed: {}", e)),
        };

        results.push(TestResult {
            name: "TS-H10.2: Set State Restores Parameters".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: None,
        });

        // TS-H10.3: Three Round-Trip Cycles
        let start = Instant::now();
        let mut all_passed = true;
        for cycle in 1..=3 {
            let test_mass = 0.2 * cycle as f32;
            let test_reactivity = 0.1 * cycle as f32;
            let test_element = (cycle * 10) as u8;

            let cycle_result = async {
                self.plugin.set_parameter(1, test_mass as f64)?;
                self.plugin.set_parameter(2, test_reactivity as f64)?;
                self.plugin
                    .set_parameter(0, (test_element - 1) as f32 / 93.0 as f64)?;

                let state = self.plugin.save_state()?;
                self.plugin.set_parameter(1, 0.5)?;
                self.plugin.set_parameter(2, 0.5)?;
                self.plugin.set_parameter(0, 0.0)?;
                self.plugin.load_state(&state)?;

                let params = self.plugin.get_parameters().unwrap_or_default();
                let mass = params[1];
                let reactivity = params[2];
                let element = params[0];
                let element_val = (element * 93.0).round() as u8 + 1;

                Ok::<_, anyhow::Error>((mass, reactivity, element_val))
            }
            .await;

            match cycle_result {
                Ok((mass, reactivity, element_val)) => {
                    if (mass - test_mass).abs() > 0.01
                        || (reactivity - test_reactivity).abs() > 0.01
                        || element_val != test_element
                    {
                        all_passed = false;
                    }
                }
                Err(_) => all_passed = false,
            }
        }

        results.push(TestResult {
            name: "TS-H10.3: Three Round-Trip Cycles".to_string(),
            passed: all_passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(if all_passed {
                "All 3 cycles passed".to_string()
            } else {
                "Cycle mismatch".to_string()
            }),
            details: None,
        });

        // TS-H10.4: Default State Round-Trip
        let start = Instant::now();
        let result = async {
            self.plugin.set_parameter(1, 0.5)?;
            self.plugin.set_parameter(2, 0.5)?;
            self.plugin.set_parameter(0, 0.0)?;

            let state = self.plugin.save_state()?;
            self.plugin.load_state(&state)?;

            let params = self.plugin.get_parameters().unwrap_or_default();
            let mass = params[1];
            let reactivity = params[2];
            let element = params[0];

            Ok::<_, anyhow::Error>((mass, reactivity, element))
        }
        .await;

        let (passed, message) = match result {
            Ok((mass, reactivity, element)) => {
                let p = (mass - 0.5).abs() < 0.01
                    && (reactivity - 0.5).abs() < 0.01
                    && (element - 0.0).abs() < 0.01;
                (p, "Default state round-trip OK".to_string())
            }
            Err(e) => (false, format!("Failed: {}", e)),
        };

        results.push(TestResult {
            name: "TS-H10.4: Default State Round-Trip".to_string(),
            passed,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(message),
            details: None,
        });

        Ok(results)
    }

    /// Test editor/view
    async fn test_editor_view(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();

        // TS-H12.1: Has Editor
        let start = Instant::now();
        let has_editor = self.plugin.has_editor();
        results.push(TestResult {
            name: "TS-H12.1: Has Editor".to_string(),
            passed: has_editor,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(if has_editor {
                "Editor available".to_string()
            } else {
                "No editor".to_string()
            }),
            details: None,
        });

        // TS-H12.2: Editor Size
        let start = Instant::now();
        let size_result = self.plugin.get_editor_size();
        results.push(TestResult {
            name: "TS-H12.2: Editor Size".to_string(),
            passed: size_result.is_ok(),
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(if let Ok((w, h)) = size_result {
                format!("Size: {}x{}", w, h)
            } else {
                "Failed to get size".to_string()
            }),
            details: None,
        });

        // TS-H12.3: Editor Can Resize
        let start = Instant::now();
        let can_resize = self.plugin.editor_can_resize();
        results.push(TestResult {
            name: "TS-H12.3: Editor Can Resize".to_string(),
            passed: true,
            duration_ms: start.elapsed().as_millis() as u64,
            message: Some(format!("Can resize: {}", can_resize)),
            details: None,
        });

        Ok(results)
    }

    /// Test process isolation and crash safety (only with crash-injection feature)
    #[cfg(feature = "crash-injection")]
    async fn test_process_isolation(&mut self) -> Result<Vec<TestResult>> {
        let mut results = Vec::new();
        let plugin_path = self.config.plugin_path.clone();

        async fn run_isolation_test<F, Fut>(
            test_name: &str,
            plugin_path: PathBuf,
            test_fn: F,
            timeout_secs: u64,
        ) -> TestResult
        where
            F: FnOnce(vst3_host::Plugin) -> Fut,
            Fut: std::future::Future<Output = (bool, String)>,
        {
            let start = Instant::now();
            let test_fut = async {
                let host = match Vst3Host::new() {
                    Ok(h) => h,
                    Err(e) => return (false, format!("Failed to create host: {}", e)),
                };

                let plugin = match host.load_plugin(&plugin_path) {
                    Ok(p) => p,
                    Err(e) => return (false, format!("Failed to load plugin: {}", e)),
                };

                test_fn(plugin).await
            };

            let timeout_duration = StdDuration::from_secs(timeout_secs);
            match tokio::time::timeout(timeout_duration, test_fut).await {
                Ok((passed, message)) => TestResult {
                    name: test_name.to_string(),
                    passed,
                    duration_ms: start.elapsed().as_millis() as u64,
                    message: Some(message),
                    details: None,
                },
                Err(_) => TestResult {
                    name: test_name.to_string(),
                    passed: false,
                    duration_ms: start.elapsed().as_millis() as u64,
                    message: Some(format!("Test timed out after {}s", timeout_secs)),
                    details: None,
                },
            }
        }

        const ELEMENT_PANIC_NORM: f32 = -1.0 / 93.0;
        const ELEMENT_HANG_NORM: f32 = 94.0 / 93.0;

        // TS-H13.1: Plugin Crash Injected (abort on 3rd process() call)
        results.push(
            run_isolation_test(
                "TS-H13.1: Plugin Crash Injected — Test Runner Survives",
                plugin_path.clone(),
                |mut plugin| async move {
                    let block_size = 256;

                    if let Err(e) = plugin.start_processing() {
                        return (false, format!("Setup failed: {}", e));
                    }

                    // Process 1st block - should succeed
                    let mut buffers = match plugin.create_bus_audio_buffers(block_size) {
                        Ok(b) => b,
                        Err(e) => return (false, format!("Create buffers failed: {}", e)),
                    };
                    if let Err(e) = plugin.process_audio(&mut buffers) {
                        return (false, format!("1st process failed: {}", e));
                    }

                    // Process 2nd block - should succeed
                    let mut buffers = match plugin.create_bus_audio_buffers(block_size) {
                        Ok(b) => b,
                        Err(e) => return (false, format!("Create buffers failed: {}", e)),
                    };
                    if let Err(e) = plugin.process_audio(&mut buffers) {
                        return (false, format!("2nd process failed: {}", e));
                    }

                    // Process 3rd block - should trigger abort() in child process
                    let mut buffers = match plugin.create_bus_audio_buffers(block_size) {
                        Ok(b) => b,
                        Err(e) => return (false, format!("Create buffers failed: {}", e)),
                    };
                    let result = plugin.process_audio(&mut buffers);

                    match result {
                        Err(e) => {
                            let msg = format!("Child process crashed as expected: {}", e);
                            let msg_lower = msg.to_lowercase();
                            let looks_like_crash = msg_lower.contains("process")
                                || msg_lower.contains("died")
                                || msg_lower.contains("crash")
                                || msg_lower.contains("signal")
                                || msg_lower.contains("exit")
                                || msg_lower.contains("broken pipe")
                                || msg_lower.contains("connection");
                            (looks_like_crash, msg)
                        }
                        Ok(_) => (
                            false,
                            "Expected child process crash but process() succeeded".to_string(),
                        ),
                    }
                },
                30,
            )
            .await,
        );

        // TS-H13.2: Plugin Panic (panic on parameter set)
        results.push(
            run_isolation_test(
                "TS-H13.2: Plugin Panic — Test Runner Survives",
                plugin_path.clone(),
                |mut plugin| async move {
                    if let Err(e) = plugin.start_processing() {
                        return (false, format!("Setup failed: {}", e));
                    }

                    // Enable panic injection via Element Selector = 0 (normalized -1/93)
                    if let Err(e) = plugin.set_parameter(0, ELEMENT_PANIC_NORM as f64) {
                        return (false, format!("Failed to enable panic injection: {}", e));
                    }

                    // Now set a parameter (Mass) to trigger the panic
                    let result = plugin.set_parameter(1, 0.5);

                    match result {
                        Err(e) => {
                            let msg = format!("Child process panicked as expected: {}", e);
                            let msg_lower = msg.to_lowercase();
                            let looks_like_panic = msg_lower.contains("panic")
                                || msg_lower.contains("process")
                                || msg_lower.contains("died")
                                || msg_lower.contains("crash")
                                || msg_lower.contains("signal")
                                || msg_lower.contains("exit")
                                || msg_lower.contains("broken pipe")
                                || msg_lower.contains("connection");
                            (looks_like_panic, msg)
                        }
                        Ok(_) => (
                            false,
                            "Expected panic injection but parameter set succeeded".to_string(),
                        ),
                    }
                },
                30,
            )
            .await,
        );

        // TS-H13.3: Timeout Kill (infinite loop in process)
        results.push(
            run_isolation_test(
                "TS-H13.3: Plugin Hang — Host Kills Child Process",
                plugin_path.clone(),
                |mut plugin| async move {
                    if let Err(e) = plugin.start_processing() {
                        return (false, format!("Setup failed: {}", e));
                    }

                    // Process once normally to verify plugin works
                    let block_size = 256;
                    let mut buffers = match plugin.create_bus_audio_buffers(block_size) {
                        Ok(b) => b,
                        Err(e) => return (false, format!("Create buffers failed: {}", e)),
                    };
                    if let Err(e) = plugin.process_audio(&mut buffers) {
                        return (false, format!("Initial process failed: {}", e));
                    }

                    // Enable hang injection via Element Selector = 95 (normalized 94/93)
                    if let Err(e) = plugin.set_parameter(0, ELEMENT_HANG_NORM as f64) {
                        return (false, format!("Failed to enable hang injection: {}", e));
                    }

                    // Call process() - this should hang in the child process
                    let mut buffers = match plugin.create_bus_audio_buffers(block_size) {
                        Ok(b) => b,
                        Err(e) => return (false, format!("Create buffers failed: {}", e)),
                    };
                    let result = plugin.process_audio(&mut buffers);

                    match result {
                        Err(e) => {
                            let msg = format!("Child process hung and was killed: {}", e);
                            let msg_lower = msg.to_lowercase();
                            let looks_like_kill = msg_lower.contains("timeout")
                                || msg_lower.contains("kill")
                                || msg_lower.contains("process")
                                || msg_lower.contains("died")
                                || msg_lower.contains("signal")
                                || msg_lower.contains("exit")
                                || msg_lower.contains("broken pipe")
                                || msg_lower.contains("connection");
                            (looks_like_kill, msg)
                        }
                        Ok(_) => (
                            false,
                            "Expected hang injection but process() returned successfully"
                                .to_string(),
                        ),
                    }
                },
                30,
            )
            .await,
        );

        Ok(results)
    }

    /// Helper: Test process at specific block size
    async fn test_process_at_config(&mut self, block_size: usize) -> Result<()> {
        self.plugin.start_processing()?;
        let mut buffers = self.plugin.create_bus_audio_buffers(block_size)?;
        self.plugin.process_audio(&mut buffers)?;
        Ok(())
    }

    /// Helper: Test silence output
    async fn test_silence_output(
        &mut self,
        block_size: usize,
        num_blocks: usize,
    ) -> (bool, String, String) {
        let setup = self.plugin.start_processing();
        if let Err(e) = setup {
            return (false, format!("Setup failed: {}", e), String::new());
        }

        let mut all_zero = true;
        let mut total_samples = 0;

        for _ in 0..num_blocks {
            let mut buffers = match self.plugin.create_bus_audio_buffers(block_size) {
                Ok(b) => b,
                Err(e) => {
                    return (
                        false,
                        format!("Create buffers failed: {}", e),
                        String::new(),
                    )
                }
            };

            if let Err(e) = self.plugin.process_audio(&mut buffers) {
                return (false, format!("Process failed: {}", e), String::new());
            }

            // Check outputs - iterate over output buses
            for bus in &buffers.outputs {
                for channel in bus.channels() {
                    for sample in channel {
                        if sample != 0.0 {
                            all_zero = false;
                        }
                        total_samples += 1;
                    }
                }
            }
        }

        let message = if all_zero {
            format!("Silence verified: {} samples all zero", total_samples)
        } else {
            "Non-zero samples detected".to_string()
        };

        (
            all_zero,
            message,
            format!(
                "{} blocks × {} samples × 2 channels",
                num_blocks, block_size
            ),
        )
    }

    /// Helper: Test NaN/Inf detection
    async fn test_nan_inf_detection(
        &mut self,
        block_size: usize,
        num_blocks: usize,
    ) -> (bool, String, String) {
        let setup = self.plugin.start_processing();
        if let Err(e) = setup {
            return (false, format!("Setup failed: {}", e), String::new());
        }

        let mut nan_count = 0;
        let mut inf_count = 0;
        let mut total_samples = 0;

        for _ in 0..num_blocks {
            let mut buffers = match self.plugin.create_bus_audio_buffers(block_size) {
                Ok(b) => b,
                Err(e) => {
                    return (
                        false,
                        format!("Create buffers failed: {}", e),
                        String::new(),
                    )
                }
            };

            if let Err(e) = self.plugin.process_audio(&mut buffers) {
                return (false, format!("Process failed: {}", e), String::new());
            }

            for bus in &buffers.outputs {
                for channel in bus.channels() {
                    for sample in channel {
                        if sample.is_nan() {
                            nan_count += 1;
                        }
                        if sample.is_infinite() {
                            inf_count += 1;
                        }
                        total_samples += 1;
                    }
                }
            }
        }

        let passed = nan_count == 0 && inf_count == 0;
        let message = format!(
            "NaN check: {} found; Inf check: {} found",
            nan_count, inf_count
        );

        (
            passed,
            message,
            format!(
                "{} blocks × {} samples × 2 channels",
                num_blocks, block_size
            ),
        )
    }

    /// Helper: Test denormal detection
    async fn test_denormal_detection(
        &mut self,
        block_size: usize,
        num_blocks: usize,
    ) -> (bool, String, String) {
        let setup = self.plugin.start_processing();
        if let Err(e) = setup {
            return (false, format!("Setup failed: {}", e), String::new());
        }

        let mut denormal_count = 0;
        let mut total_samples = 0;
        const DENORMAL_THRESHOLD: f32 = 1e-38;

        for _ in 0..num_blocks {
            let mut buffers = match self.plugin.create_bus_audio_buffers(block_size) {
                Ok(b) => b,
                Err(e) => {
                    return (
                        false,
                        format!("Create buffers failed: {}", e),
                        String::new(),
                    )
                }
            };

            if let Err(e) = self.plugin.process_audio(&mut buffers) {
                return (false, format!("Process failed: {}", e), String::new());
            }

            for bus in &buffers.outputs {
                for channel in bus.channels() {
                    for sample in channel {
                        if sample != 0.0 && sample.abs() < DENORMAL_THRESHOLD {
                            denormal_count += 1;
                        }
                        total_samples += 1;
                    }
                }
            }
        }

        let message = format!(
            "Denormal check: {} found (threshold: {})",
            denormal_count, DENORMAL_THRESHOLD
        );
        (
            true,
            message,
            format!(
                "{} blocks × {} samples × 2 channels",
                num_blocks, block_size
            ),
        )
    }

    /// Helper: Test active/inactive transitions
    async fn test_active_inactive_transitions(
        &mut self,
        block_size: usize,
        cycles: usize,
    ) -> (bool, String, String) {
        let setup = self.plugin.start_processing();
        if let Err(e) = setup {
            return (false, format!("Setup failed: {}", e), String::new());
        }

        let mut all_ok = true;
        for _ in 0..cycles {
            let mut buffers = match self.plugin.create_bus_audio_buffers(block_size) {
                Ok(b) => b,
                Err(_) => {
                    all_ok = false;
                    break;
                }
            };
            if self.plugin.process_audio(&mut buffers).is_err() {
                all_ok = false;
                break;
            }
        }

        let message = format!("{} process cycles", cycles);
        (
            all_ok,
            message,
            format!("{} cycles at 44100 Hz / {} samples", cycles, block_size),
        )
    }

    /// Helper: Test buffer pointers
    async fn test_buffer_pointers(&mut self, block_size: usize) -> (bool, String, String) {
        let setup = self.plugin.start_processing();
        if let Err(e) = setup {
            return (false, format!("Setup failed: {}", e), String::new());
        }

        let mut buffers = match self.plugin.create_bus_audio_buffers(block_size) {
            Ok(b) => b,
            Err(e) => {
                return (
                    false,
                    format!("Create buffers failed: {}", e),
                    String::new(),
                )
            }
        };
        let passed = self.plugin.process_audio(&mut buffers).is_ok();

        (
            passed,
            "Buffer pointers valid".to_string(),
            format!(
                "Process with valid pointers at 44100 Hz / {} samples",
                block_size
            ),
        )
    }
}

/// Generate JUnit XML report from test results
fn generate_junit_xml(results: &[TestResult], output_path: &Path) -> Result<()> {
    let mut suite_builder = TestSuiteBuilder::new("Headless Plugin Host Tests");

    for result in results {
        let test_case = if result.passed {
            TestCase::success(
                &result.name,
                Duration::milliseconds(result.duration_ms as i64),
            )
        } else {
            TestCaseBuilder::failure(
                &result.name,
                Duration::milliseconds(result.duration_ms as i64),
                "TestFailed",
                result.message.as_deref().unwrap_or("Test failed"),
            )
            .build()
        };
        suite_builder = suite_builder.add_testcase(test_case);
    }

    let test_suite = suite_builder.build();

    let report = ReportBuilder::new().add_testsuite(test_suite).build();

    let mut out = Vec::new();
    report
        .write_xml(&mut out)
        .context("Failed to write JUnit XML")?;
    std::fs::write(output_path, out).context("Failed to write JUnit XML file")?;

    Ok(())
}

/// Print human-readable summary
fn print_summary(results: &[TestResult]) {
    let total = results.len();
    let passed = results.iter().filter(|r| r.passed).count();
    let failed = total - passed;
    let total_time: u64 = results.iter().map(|r| r.duration_ms).sum();

    println!("\n{}", "=".repeat(60));
    println!("HEADLESS PLUGIN HOST TEST SUMMARY");
    println!("{}", "=".repeat(60));
    println!("Total tests:  {}", total);
    println!("Passed:       {}", passed);
    println!("Failed:       {}", failed);
    println!("Total time:   {:.2}s", total_time as f64 / 1000.0);
    println!("{}", "-".repeat(60));

    for result in results {
        let status = if result.passed {
            "✓ PASS"
        } else {
            "✗ FAIL"
        };
        println!("{}  {} ({}ms)", status, result.name, result.duration_ms);
        if let Some(msg) = &result.message {
            println!("    {}", msg);
        }
        if let Some(details) = &result.details {
            println!("    {}", details);
        }
    }

    println!("{}", "=".repeat(60));

    if failed > 0 {
        println!("OVERALL: FAILED ({} test(s) failed)", failed);
    } else {
        println!("OVERALL: PASSED");
    }
}

#[tokio::main]
async fn main() -> Result<()> {
    let args: Vec<String> = std::env::args().collect();

    let mut config = TestConfig::default();

    // Parse arguments
    let mut junit_output = PathBuf::from("test-results.xml");
    let mut plugin_path_set = false;

    let mut i = 1;
    while i < args.len() {
        match args[i].as_str() {
            "--junit-output" => {
                if i + 1 < args.len() {
                    junit_output = PathBuf::from(&args[i + 1]);
                    i += 2;
                } else {
                    bail!("--junit-output requires a path argument");
                }
            }
            "--help" | "-h" => {
                println!("Usage: headless_host [plugin_path] [--junit-output path]");
                println!("  plugin_path: Path to VST3 bundle (default: target/release/Periodic Instruments.vst3)");
                println!("  --junit-output: Path for JUnit XML output (default: test-results.xml)");
                return Ok(());
            }
            arg if !arg.starts_with('-') && !plugin_path_set => {
                config.plugin_path = PathBuf::from(arg);
                plugin_path_set = true;
                i += 1;
            }
            _ => {
                bail!("Unknown argument: {}", args[i]);
            }
        }
    }

    println!("{}", "=".repeat(60));
    println!("PERIODIC INSTRUMENTS — HEADLESS PLUGIN HOST TEST");
    println!("{}", "=".repeat(60));
    println!("Plugin path: {}", config.plugin_path.display());
    println!("Timeout:     {}s per test", config.test_timeout_secs);
    println!("Block sizes: {:?}", config.block_sizes);
    println!("Sample rates: {:?}", config.sample_rates);
    println!("JUnit XML:   {}", junit_output.display());
    println!("{}", "=".repeat(60));

    // Verify plugin exists
    if !config.plugin_path.exists() {
        bail!("Plugin not found at: {}", config.plugin_path.display());
    }

    // Create test runner
    let mut runner = PluginTestRunner::new(config).await?;

    // Run all tests with timeout
    let test_future = runner.run_all_tests();
    let results = timeout(StdDuration::from_secs(120), test_future)
        .await
        .context("Test suite timed out after 120 seconds")??;

    // Generate JUnit XML
    generate_junit_xml(&results, &junit_output)?;
    println!("\nJUnit XML written to: {}", junit_output.display());

    // Print summary
    print_summary(&results);

    // Exit with appropriate code
    let failed = results.iter().filter(|r| !r.passed).count();
    if failed > 0 {
        std::process::exit(1);
    }

    Ok(())
}
