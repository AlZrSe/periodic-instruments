//! CXX build configuration for VSTGUI FFI bridge
//!
//! This file is used by cxx-build to generate the C++/Rust FFI bindings.

fn main() {
    // This is a placeholder - the actual CXX bridge is defined in ffi.rs
    // cxx-build will process the #[cxx::bridge] module in ffi.rs
    
    // Tell cargo to rerun if these change
    println!("cargo:rerun-if-changed=ffi.rs");
    println!("cargo:rerun-if-changed=../vstgui/editor.h");
    println!("cargo:rerun-if-changed=../vstgui/parameter_sync.h");
}