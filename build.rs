//! Build script for VST3 plugin bundle creation with VSTGUI4 integration
//!
//! This build script:
//! 1. Locates the VST3 SDK (via VST3_SDK env var or default locations)
//! 2. Configures vst3-sys crate
//! 3. Builds VSTGUI4 via CMake (FetchContent)
//! 4. Builds CXX FFI bridge for VSTGUI
//! 5. Creates the .vst3 bundle structure after build

use std::env;
use std::path::{Path, PathBuf};
use std::process::Command;

fn main() {
    // Tell cargo to rerun if these change
    println!("cargo:rerun-if-changed=build.rs");
    println!("cargo:rerun-if-env-changed=VST3_SDK");
    println!("cargo:rerun-if-changed=CMakeLists.txt");
    println!("cargo:rerun-if-changed=vstgui/CMakeLists.txt");
    println!("cargo:rerun-if-changed=vstgui/*.h");
    println!("cargo:rerun-if-changed=vstgui/*.cpp");

    // Find VST3 SDK
    let vst3_sdk = find_vst3_sdk();

    if let Some(sdk_path) = vst3_sdk {
        println!("cargo:rustc-env=VST3_SDK={}", sdk_path.display());
        println!("cargo:info=VST3 SDK found at: {}", sdk_path.display());
    } else {
        println!("cargo:warning=VST3 SDK not found. Set VST3_SDK environment variable or install SDK to default location.");
        println!("cargo:warning=On Windows: C:\\Program Files\\Steinberg\\VST3 SDK");
        println!("cargo:warning=On Linux: /usr/local/vst3sdk or /opt/vst3sdk");
        println!("cargo:warning=On macOS: /Library/Audio/Plug-Ins/VST3/ or /usr/local/vst3sdk");
    }

    // Set up vst3-sys
    println!("cargo:rustc-cfg=vst3_sdk_found");

    // Build VSTGUI4 via CMake
    build_vstgui();

    // Platform-specific linker args
    if cfg!(target_os = "windows") {
        println!("cargo:rustc-link-lib=static=periodic_instruments_editor");
        println!("cargo:rustc-link-lib=static=vstgui");
        println!("cargo:rustc-link-lib=static=vstgui_uidescription");
        println!("cargo:rustc-link-lib=user32");
        println!("cargo:rustc-link-lib=gdi32");
        println!("cargo:rustc-link-lib=ole32");
        println!("cargo:rustc-link-lib=oleaut32");
        println!("cargo:rustc-link-lib=uuid");
    } else if cfg!(target_os = "linux") {
        println!("cargo:rustc-link-lib=static=periodic_instruments_editor");
        // The editor archive references VSTGUI symbols; uidescription itself
        // references vstgui, so emit them in dependency order.
        println!("cargo:rustc-link-lib=static=vstgui_uidescription");
        println!("cargo:rustc-link-lib=static=vstgui");
        println!("cargo:rustc-link-lib=dylib=dl");
        println!("cargo:rustc-link-lib=dylib=pthread");
        println!("cargo:rustc-link-lib=dylib=rt");
        println!("cargo:rustc-link-lib=X11");
        println!("cargo:rustc-link-lib=Xext");
        // VSTGUI4's Linux backend pulls in xcb, xkbcommon, glib, cairo,
        // pango, fontconfig, freetype and wayland client libraries. They are
        // linked PRIVATE into the static C++ archive, so Rust must emit them
        // explicitly to resolve symbols in the final cdylib.
        emit_linux_pkg_config_libs();
    } else if cfg!(target_os = "macos") {
        println!("cargo:rustc-link-lib=static=periodic_instruments_editor");
        println!("cargo:rustc-link-lib=framework=Cocoa");
        println!("cargo:rustc-link-lib=framework=CoreGraphics");
        println!("cargo:rustc-link-lib=framework=QuartzCore");
        println!("cargo:rustc-link-lib=framework=Metal");
        println!("cargo:rustc-link-lib=framework=Foundation");
    }

    // Link search paths for periodic_instruments_editor / vstgui /
    // vstgui_uidescription are emitted by build_vstgui() above, based on
    // where the libraries actually are on disk. Hard-coding them here
    // (e.g. ".../lib/release" while CMake writes ".../lib/Release", or
    // "target/release" while CMake wrote the editor lib elsewhere) is
    // what caused: LINK : fatal error LNK1181: cannot open input file
    // "periodic_instruments_editor.lib".

    // Post-build: create VST3 bundle
    if env::var("CARGO_CFG_TARGET_FAMILY").unwrap_or_default() != "wasm" {
        create_vst3_bundle();
    }
}

/// Emit `cargo:rustc-link-*` directives for the Linux libraries required by
/// VSTGUI4's X11/cairo/pango backend (queried from pkg-config so transitive
/// dependencies are covered as well).
fn emit_linux_pkg_config_libs() {
    let modules = [
        "x11",
        "xext",
        "xcb",
        "xcb-util",
        "xcb-cursor",
        "xcb-keysyms",
        "xcb-xkb",
        "xkbcommon",
        "xkbcommon-x11",
        "glib-2.0",
        "cairo",
        "pangocairo",
        "pangoft2",
        "fontconfig",
        "freetype2",
        "wayland-client",
        "wayland-cursor",
        "wayland-egl",
    ];
    let mut args: Vec<&str> = vec!["--libs-only-L", "--libs-only-l"];
    args.extend(modules);
    match Command::new("pkg-config").args(&args).output() {
        Ok(output) if output.status.success() => {
            let stdout = String::from_utf8_lossy(&output.stdout);
            let mut seen = std::collections::HashSet::new();
            for token in stdout.split_whitespace() {
                if let Some(lib) = token.strip_prefix("-l") {
                    if seen.insert(lib.to_string()) {
                        println!("cargo:rustc-link-lib=dylib={}", lib);
                    }
                } else if let Some(dir) = token.strip_prefix("-L") {
                    println!("cargo:rustc-link-search=native={}", dir);
                }
            }
        }
        Ok(output) => {
            println!(
                "cargo:warning=pkg-config failed for VSTGUI Linux libraries: {}",
                String::from_utf8_lossy(&output.stderr)
            );
        }
        Err(err) => {
            println!(
                "cargo:warning=pkg-config not available for VSTGUI Linux libraries: {}",
                err
            );
        }
    }
}

/// Find VST3 SDK installation
fn find_vst3_sdk() -> Option<PathBuf> {
    // 0. Check git submodule first (vst3sdk/)
    let manifest_dir = env::var("CARGO_MANIFEST_DIR").unwrap_or_default();
    let submodule_path = PathBuf::from(&manifest_dir).join("vst3sdk");
    if submodule_path.exists() && submodule_path.join("public.sdk").exists() {
        println!(
            "cargo:info=Found VST3 SDK in submodule: {}",
            submodule_path.display()
        );
        return Some(submodule_path);
    }

    // 1. Check environment variable
    if let Ok(sdk) = env::var("VST3_SDK") {
        let path = PathBuf::from(&sdk);
        if path.exists() {
            return Some(path);
        }
    }

    // 2. Check default locations by platform
    let default_paths = if cfg!(target_os = "windows") {
        vec![
            PathBuf::from(r"C:\Program Files\Steinberg\VST3 SDK"),
            PathBuf::from(r"C:\Program Files (x86)\Steinberg\VST3 SDK"),
            PathBuf::from(r"C:\VST3 SDK"),
        ]
    } else if cfg!(target_os = "linux") {
        vec![
            PathBuf::from("/usr/local/vst3sdk"),
            PathBuf::from("/opt/vst3sdk"),
            PathBuf::from("/usr/include/vst3sdk"),
            PathBuf::from("/home/linuxbrew/.linuxbrew/include/vst3sdk"),
        ]
    } else if cfg!(target_os = "macos") {
        vec![
            PathBuf::from("/Library/Audio/Plug-Ins/VST3/"),
            PathBuf::from("/usr/local/vst3sdk"),
        ]
    } else {
        vec![]
    };

    default_paths.into_iter().find(|path| path.exists())
}

/// Absolute Cargo target directory, honouring CARGO_TARGET_DIR.
fn cargo_target_dir(manifest_dir: &Path) -> PathBuf {
    match env::var("CARGO_TARGET_DIR") {
        Ok(dir) if !dir.is_empty() => {
            let path = PathBuf::from(dir);
            if path.is_absolute() {
                path
            } else {
                manifest_dir.join(path)
            }
        }
        _ => manifest_dir.join("target"),
    }
}

/// CMake/MSBuild configuration name for a Cargo profile.
/// Cargo uses lowercase ("release"/"debug"); CMake VS generator and its
/// output dirs use "Release"/"Debug". Mixing them up produced paths like
/// target/target/release/Release/ and link-search dirs that never match.
fn cmake_profile_name(profile: &str) -> String {
    match profile {
        "release" => "Release".to_string(),
        "debug" => "Debug".to_string(),
        other => {
            let mut chars = other.chars();
            match chars.next() {
                Some(first) => first.to_ascii_uppercase().to_string() + chars.as_str(),
                None => other.to_string(),
            }
        }
    }
}

fn static_lib_file_name(stem: &str) -> String {
    if cfg!(target_os = "windows") {
        format!("{stem}.lib")
    } else {
        format!("lib{stem}.a")
    }
}

/// Candidate locations (most likely first) for a built static library.
/// Covers the intended output dir, the Cargo profile dir (whose case
/// differs on Windows), and the legacy double-`target/` location left
/// by the old ARCHIVE_OUTPUT_DIRECTORY, so stale build trees keep working.
fn lib_candidates(
    manifest_dir: &Path,
    target_root: &Path,
    build_dir: &Path,
    profile: &str,
    cmake_profile: &str,
    stem: &str,
) -> Vec<PathBuf> {
    let file = static_lib_file_name(stem);
    let mut candidates: Vec<PathBuf> = Vec::new();
    let mut push = |dir: PathBuf| {
        let path = dir.join(&file);
        if !candidates.contains(&path) {
            candidates.push(path);
        }
    };

    // periodic_instruments_editor: PERIODIC_EDITOR_OUTPUT_DIR passed to CMake
    // is <target_root>/<cmake_profile>; multi-config generators may append
    // the configuration subdir themselves, so check both shapes.
    // vstgui / vstgui_uidescription live under the CMake build tree.
    let bases: Vec<PathBuf> = if stem == "periodic_instruments_editor" {
        vec![
            target_root.join(cmake_profile),
            target_root.join(profile),
            target_root.join("target").join(profile).join(cmake_profile),
            target_root.join("target").join(cmake_profile),
            target_root.join("target").join(profile),
            build_dir.join("vstgui").join(cmake_profile),
            build_dir.join("vstgui").join(profile),
            build_dir.join(cmake_profile),
            manifest_dir.join("target").join(cmake_profile),
            manifest_dir.join("target").join(profile),
        ]
    } else if stem == "vstgui" {
        vec![
            build_dir
                .join("vst3sdk")
                .join("vstgui4")
                .join("vstgui")
                .join("lib"),
            build_dir
                .join("vst3sdk")
                .join("vstgui4")
                .join("vstgui")
                .join("lib")
                .join(cmake_profile),
            build_dir
                .join("vst3sdk")
                .join("vstgui4")
                .join("vstgui")
                .join("lib")
                .join(profile),
            build_dir.join("vstgui").join("lib").join(cmake_profile),
        ]
    } else {
        // vstgui_uidescription
        vec![
            build_dir
                .join("vst3sdk")
                .join("vstgui4")
                .join("vstgui")
                .join("uidescription"),
            build_dir
                .join("vst3sdk")
                .join("vstgui4")
                .join("vstgui")
                .join("uidescription")
                .join(cmake_profile),
            build_dir
                .join("vst3sdk")
                .join("vstgui4")
                .join("vstgui")
                .join("uidescription")
                .join(profile),
            build_dir
                .join("vstgui")
                .join("uidescription")
                .join(cmake_profile),
        ]
    };
    for base in bases {
        push(base.clone());
        // Multi-config generators appending <config> to the intended dir.
        push(base.join(cmake_profile));
        push(base.join(profile));
    }
    candidates
}

fn find_lib(candidates: &[PathBuf]) -> Option<PathBuf> {
    candidates.iter().find(|path| path.exists()).cloned()
}

/// Build VSTGUI4 via CMake, emit link-search dirs for the libraries it
/// produced, and panic with an actionable message if anything is missing.
///
/// Previously this only printed `cargo:warning=` on CMake failure and
/// returned, after which main() unconditionally told rustc to link
/// `periodic_instruments_editor.lib` from a hand-computed directory that
/// did not contain it. The result was the opaque downstream error:
///   LINK : fatal error LNK1181: cannot open input file
///          "periodic_instruments_editor.lib"
fn build_vstgui() {
    #[allow(unused_variables)]
    let manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());
    let profile = env::var("PROFILE").unwrap_or_else(|_| "release".to_string());
    let cmake_profile = cmake_profile_name(&profile);
    let target_root = cargo_target_dir(&manifest_dir);
    // Use a separate build tree from pre-PIC caches so stale static
    // libraries without -fPIC are never reused when linking the Rust
    // cdylib/example shared objects on Linux.
    let build_dir = target_root.join("vstgui_build_pic").join(&profile);
    std::fs::create_dir_all(&build_dir).ok();

    let editor_candidates = lib_candidates(
        &manifest_dir,
        &target_root,
        &build_dir,
        &profile,
        &cmake_profile,
        "periodic_instruments_editor",
    );
    let vstgui_candidates = lib_candidates(
        &manifest_dir,
        &target_root,
        &build_dir,
        &profile,
        &cmake_profile,
        "vstgui",
    );
    let uidesc_candidates = lib_candidates(
        &manifest_dir,
        &target_root,
        &build_dir,
        &profile,
        &cmake_profile,
        "vstgui_uidescription",
    );

    let mut editor = find_lib(&editor_candidates);
    let mut vstgui = find_lib(&vstgui_candidates);
    let mut uidesc = find_lib(&uidesc_candidates);

    if editor.is_some() && vstgui.is_some() && uidesc.is_some() {
        println!("cargo:info=VSTGUI4 libraries already exist, skipping CMake build");
    } else {
        println!(
            "cargo:info=Building VSTGUI4 via CMake in {}",
            build_dir.display()
        );

        // Where the editor static lib must land: <target>/<CMakeProfile>.
        // Passed explicitly so CMake does not guess from a relative path.
        let editor_out_dir = target_root.join(&cmake_profile);

        // Platform-specific generator arguments. Windows runners ship varying
        // Visual Studio versions (e.g. VS 18 2026 on newer images, VS 17 2022
        // on older ones), so probe known generators instead of hard-coding
        // one and failing configuration outright.
        #[allow(unused_mut)]
        let mut generator_attempts: Vec<Vec<&str>> = vec![vec![]];
        if cfg!(target_os = "windows") {
            generator_attempts = vec![
                vec!["-G", "Visual Studio 18 2026", "-A", "x64"],
                vec!["-G", "Visual Studio 17 2022", "-A", "x64"],
            ];
        }

        let sdk_path = find_vst3_sdk();
        let mut configured = false;
        let mut last_error = String::new();
        for (attempt_index, generator_args) in generator_attempts.iter().enumerate() {
            // Start from a clean build tree so a failed configure attempt
            // (e.g. unsupported generator) cannot poison the next one with a
            // mismatched CMakeCache.txt.
            if build_dir.exists() {
                std::fs::remove_dir_all(&build_dir).ok();
            }
            std::fs::create_dir_all(&build_dir).ok();

            let mut cmake_cmd = Command::new("cmake");
            cmake_cmd.current_dir(&manifest_dir).args([
                "-B",
                build_dir.to_str().unwrap(),
                "-S",
                manifest_dir.to_str().unwrap(),
                "-DCMAKE_BUILD_TYPE=",
                "-DCMAKE_POSITION_INDEPENDENT_CODE=ON",
                &format!("-DPERIODIC_EDITOR_OUTPUT_DIR={}", editor_out_dir.display()),
                "-DVSTGUI_STANDALONE=OFF",
                "-DVSTGUI_TOOLS=OFF",
            ]);

            // Add VST3_SDK if found
            if let Some(sdk) = &sdk_path {
                cmake_cmd.arg(format!("-DVST3_SDK={}", sdk.display()));
            }

            cmake_cmd.args(generator_args);

            let status = cmake_cmd.status();
            if status.map(|s| s.success()).unwrap_or(false) {
                configured = true;
                if !generator_args.is_empty() {
                    println!(
                        "cargo:info=VSTGUI4 configured with generator {}",
                        generator_args[1]
                    );
                }
                break;
            }

            last_error = format!(
                "attempt {} with args {:?} failed",
                attempt_index + 1,
                generator_args
            );
            eprintln!("cargo:warning=CMake configure {}", last_error);
        }

        if !configured {
            panic!(
                "CMake configure for VSTGUI failed after all attempts ({}; see CMake \
                 output above). Cannot link periodic_instruments_editor.lib without it. \
                 Build dir: {}",
                last_error,
                build_dir.display()
            );
        }

        // Build. Use the CMake-capitalised config name: passing Cargo's
        // lowercase "release" made MSBuild use it verbatim as a directory
        // segment ($(Configuration)=release), doubling the config subdir.
        // `--parallel` keeps both Makefiles and MSBuild multi-core.
        let mut build_cmd = Command::new("cmake");
        build_cmd.current_dir(&manifest_dir).args([
            "--build",
            build_dir.to_str().unwrap(),
            "--config",
            &cmake_profile,
            "--parallel",
            "--target",
            "periodic_instruments_editor",
        ]);

        let build_status = build_cmd.status();
        if !build_status.map(|s| s.success()).unwrap_or(false) {
            panic!(
                "CMake build of periodic_instruments_editor failed \
                 (see CMake/MSBuild output above). Cannot link \
                 periodic_instruments_editor.lib without it."
            );
        }
        println!("cargo:info=VSTGUI4 editor built successfully");

        editor = find_lib(&editor_candidates);
        vstgui = find_lib(&vstgui_candidates);
        uidesc = find_lib(&uidesc_candidates);
    }

    // Fail loudly here, pointing at the exact missing file(s), instead of
    // letting link.exe fail with LNK1181 against a bare library name.
    let mut missing: Vec<String> = Vec::new();
    let mut emit_search = |lib: &Option<PathBuf>, stem: &str, candidates: &[PathBuf]| match lib {
        Some(path) => {
            if let Some(dir) = path.parent() {
                println!("cargo:rustc-link-search=native={}", dir.display());
            }
        }
        None => {
            let tried: Vec<String> = candidates
                .iter()
                .take(6)
                .map(|p| p.display().to_string())
                .collect();
            missing.push(format!("{stem} (looked in: {})", tried.join(", ")));
        }
    };
    emit_search(
        &editor,
        "periodic_instruments_editor.lib",
        &editor_candidates,
    );
    emit_search(&vstgui, "vstgui.lib", &vstgui_candidates);
    emit_search(&uidesc, "vstgui_uidescription.lib", &uidesc_candidates);

    if !missing.is_empty() {
        panic!(
            "VSTGUI static libraries not found after CMake build: {}. \
             The CMake build reported success but did not produce the \
             expected libraries. Check the CMake output above and the \
             ARCHIVE_OUTPUT_DIRECTORY in vstgui/CMakeLists.txt.",
            missing.join("; ")
        );
    }
}

/// Create VST3 bundle after compilation
fn create_vst3_bundle() {
    let target_dir = env::var("CARGO_TARGET_DIR").unwrap_or_else(|_| "target".to_string());
    let profile = env::var("PROFILE").unwrap_or_else(|_| "release".to_string());
    let out_dir = PathBuf::from(&target_dir).join(&profile);

    let plugin_name = "Periodic Instruments";
    let bundle_name = format!("{}.vst3", plugin_name);

    #[cfg(target_os = "windows")]
    {
        create_windows_bundle(&out_dir, plugin_name, &bundle_name);
    }

    #[cfg(target_os = "linux")]
    {
        create_linux_bundle(&out_dir, plugin_name, &bundle_name);
    }

    #[cfg(target_os = "macos")]
    {
        create_macos_bundle(&out_dir, plugin_name, &bundle_name);
    }
}

#[cfg(target_os = "windows")]
fn create_windows_bundle(out_dir: &Path, plugin_name: &str, bundle_name: &str) {
    use std::fs;

    // VST3 on Windows loads the module binary from Contents/x86_64-win with
    // a `.vst3` extension (the file itself is a PE DLL).
    let dll_name = format!("{}.vst3", plugin_name);
    let cargo_dll = out_dir.join("periodic_instruments.dll");
    let legacy_dll = out_dir.join(format!("{}.dll", plugin_name));
    let dll_path = if cargo_dll.exists() {
        cargo_dll
    } else if legacy_dll.exists() {
        legacy_dll
    } else {
        eprintln!("Warning: DLL not found at {:?}", cargo_dll);
        return;
    };

    let bundle_dir = out_dir.join(bundle_name);
    let contents_dir = bundle_dir.join("Contents");
    let x64_dir = contents_dir.join("x86_64-win");
    let resources_dir = contents_dir.join("Resources");

    fs::create_dir_all(&x64_dir).ok();
    fs::create_dir_all(&resources_dir).ok();

    // Copy DLL
    let dest_dll = x64_dir.join(&dll_name);
    fs::copy(&dll_path, &dest_dll).ok();

    // Create moduleinfo.json
    let module_info = format!(
        r#"{{
  "factory": "{}",
  "classes": [
    {{
      "name": "{}",
      "cid": "70657269-6f64-6963-496e-737472756d65",
      "category": "Instrument|Synth",
      "version": "{}",
      "vendor": "{}",
      "sdkVersion": "3.8.1"
    }}
  ]
}}"#,
        plugin_name,
        plugin_name,
        env!("CARGO_PKG_VERSION"),
        "AlZrSe"
    );

    fs::write(resources_dir.join("moduleinfo.json"), module_info).ok();

    println!("cargo:info=Created VST3 bundle at {:?}", bundle_dir);
}

#[cfg(target_os = "linux")]
fn create_linux_bundle(out_dir: &Path, plugin_name: &str, bundle_name: &str) {
    use std::fs;

    let so_name = "libPeriodicInstruments.so".to_string();
    let so_path = out_dir.join(&so_name);

    if !so_path.exists() {
        // Try the cargo output name
        let cargo_so = out_dir.join("libperiodic_instruments.so");
        if cargo_so.exists() {
            fs::copy(&cargo_so, &so_path).ok();
        } else {
            eprintln!("Warning: Shared library not found at {:?}", so_path);
            return;
        }
    }

    let bundle_dir = out_dir.join(bundle_name);
    let contents_dir = bundle_dir.join("Contents");
    let x64_dir = contents_dir.join("x86_64-linux");
    let resources_dir = contents_dir.join("Resources");

    fs::create_dir_all(&x64_dir).ok();
    fs::create_dir_all(&resources_dir).ok();

    // Copy .so
    let dest_so = x64_dir.join(&so_name);
    fs::copy(&so_path, &dest_so).ok();

    // Create moduleinfo.json
    let module_info = format!(
        r#"{{
  "factory": "{}",
  "classes": [
    {{
      "name": "{}",
      "cid": "70657269-6f64-6963-496e-737472756d65",
      "category": "Instrument|Synth",
      "version": "{}",
      "vendor": "{}",
      "sdkVersion": "3.8.1"
    }}
  ]
}}"#,
        plugin_name,
        plugin_name,
        env!("CARGO_PKG_VERSION"),
        "AlZrSe"
    );

    fs::write(resources_dir.join("moduleinfo.json"), module_info).ok();

    println!("cargo:info=Created VST3 bundle at {:?}", bundle_dir);
}

#[cfg(target_os = "macos")]
fn create_macos_bundle(out_dir: &Path, plugin_name: &str, bundle_name: &str) {
    use std::fs;

    let dylib_name = format!("lib{}.dylib", plugin_name.replace(' ', ""));
    let dylib_path = out_dir.join(&dylib_name);

    if !dylib_path.exists() {
        let alt_dylib = out_dir.join("libperiodic_instruments.dylib");
        if alt_dylib.exists() {
            fs::copy(&alt_dylib, &dylib_path).ok();
        } else {
            eprintln!("Warning: dylib not found at {:?}", dylib_path);
            return;
        }
    }

    let bundle_dir = out_dir.join(bundle_name);
    let contents_dir = bundle_dir.join("Contents");
    let macos_dir = contents_dir.join("MacOS");
    let resources_dir = contents_dir.join("Resources");

    fs::create_dir_all(&macos_dir).ok();
    fs::create_dir_all(&resources_dir).ok();

    // Copy dylib
    let dest_dylib = macos_dir.join(plugin_name);
    fs::copy(&dylib_path, &dest_dylib).ok();

    // Create Info.plist
    let info_plist = format!(
        r#"<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleDevelopmentRegion</key>
    <string>English</string>
    <key>CFBundleExecutable</key>
    <string>{}</string>
    <key>CFBundleIdentifier</key>
    <string>com.alzrse.periodicinstruments</string>
    <key>CFBundleInfoDictionaryVersion</key>
    <string>6.0</string>
    <key>CFBundleName</key>
    <string>{}</string>
    <key>CFBundlePackageType</key>
    <string>BNDL</string>
    <key>CFBundleShortVersionString</key>
    <string>{}</string>
    <key>CFBundleVersion</key>
    <string>{}</string>
    <key>CSResourcesFileMapped</key>
    <true/>
</dict>
</plist>"#,
        plugin_name,
        plugin_name,
        env!("CARGO_PKG_VERSION"),
        env!("CARGO_PKG_VERSION")
    );

    fs::write(contents_dir.join("Info.plist"), info_plist).ok();

    // Create moduleinfo.json
    let module_info = format!(
        r#"{{
  "factory": "{}",
  "classes": [
    {{
      "name": "{}",
      "cid": "70657269-6f64-6963-496e-737472756d65",
      "category": "Instrument|Synth",
      "version": "{}",
      "vendor": "{}",
      "sdkVersion": "3.8.1"
    }}
  ]
}}"#,
        plugin_name,
        plugin_name,
        env!("CARGO_PKG_VERSION"),
        "AlZrSe"
    );

    fs::write(resources_dir.join("moduleinfo.json"), module_info).ok();

    println!("cargo:info=Created VST3 bundle at {:?}", bundle_dir);
}

/// Build CXX FFI bridge for VSTGUI callbacks
#[allow(dead_code)]
fn build_cxx_bridge() {
    let _manifest_dir = PathBuf::from(env::var("CARGO_MANIFEST_DIR").unwrap());

    println!("cargo:info=Building CXX FFI bridge for callbacks");

    // Only build the cxx bridge for Rust callbacks - the C++ editor is built via CMake
    cxx_build::bridge("src/plugin/ffi.rs")
        .flag_if_supported("-std=c++17")
        .flag_if_supported("/std:c++17")
        .compile("periodic_instruments_vstgui_callbacks");

    println!("cargo:info=CXX FFI bridge built successfully");
}
