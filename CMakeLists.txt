# VSTGUI4 CMake configuration for Periodic Instruments
# Uses VSTGUI4 bundled with VST3 SDK submodule

cmake_minimum_required(VERSION 3.20)
project(PeriodicInstrumentsVSTGUI LANGUAGES CXX)

# Use VST3 SDK from git submodule (contains VSTGUI4)
if(NOT VST3_SDK)
    set(VST3_SDK "${CMAKE_CURRENT_SOURCE_DIR}/vst3sdk")
    message(STATUS "Using VST3 SDK from submodule: ${VST3_SDK}")
else()
    message(STATUS "Using VST3 SDK from external: ${VST3_SDK}")
endif()

# VSTGUI4 is bundled inside VST3 SDK
set(VSTGUI_SOURCE_DIR "${VST3_SDK}/vstgui4")
message(STATUS "Using VSTGUI4 from VST3 SDK: ${VSTGUI_SOURCE_DIR}")

# Disable VSTGUI features we don't need
set(VSTGUI_ENABLE_SAMPLES OFF)
set(VSTGUI_ENABLE_TESTS OFF)
set(VSTGUI_ENABLE_IOS OFF)
set(VSTGUI_ENABLE_VST3 ON)
set(VSTGUI_ENABLE_WEBVIEW OFF)
# Do not build VSTGUI's standalone app/tools: we only need the libraries and
# the standalone target requires gtkmm-3.0 on Linux.
set(VSTGUI_STANDALONE OFF)
set(VSTGUI_TOOLS OFF)

# Set C++ standard
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Build as static library, but with position-independent code so the
# archives can be linked into the Rust cdylib (.so/.dylib) on Linux/macOS.
set(BUILD_SHARED_LIBS OFF)
set(CMAKE_POSITION_INDEPENDENT_CODE ON)

# Platform-specific settings
if(WIN32)
    # Windows: dynamic runtime (MD) to match Rust standard library
    if(CMAKE_BUILD_TYPE STREQUAL "Debug")
        set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreadedDebugDLL")
    else()
        set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreadedDLL")
    endif()
    # High DPI awareness
    add_compile_definitions(VSTGUI_WIN32_DPI_AWARE=1)
elseif(APPLE)
    # macOS: universal binary support handled by build script
    set(CMAKE_OSX_ARCHITECTURES "x86_64;arm64" CACHE STRING "Architectures" FORCE)
    set(CMAKE_MACOSX_RPATH ON)
endif()

# Add VSTGUI subdirectory (builds vstgui::vstgui and vstgui::vstgui_base targets)
add_subdirectory("${VSTGUI_SOURCE_DIR}")

# VSTGUI provides imported targets:
# - vstgui::vstgui (main library)
# - vstgui::vstgui_base (base library)
# - vstgui::vstgui_uidescription (UI description)
# - vstgui::vstgui_animation (animation)

# Create a convenience alias for our plugin to link against
add_library(vstgui_static INTERFACE IMPORTED)
set_target_properties(vstgui_static PROPERTIES
    INTERFACE_LINK_LIBRARIES "vstgui::vstgui;vstgui::vstgui_base"
    INTERFACE_INCLUDE_DIRECTORIES "${VSTGUI_SOURCE_DIR}/lib/vstgui4"
)

# Also make VST3 SDK include directory available
target_include_directories(vstgui_static INTERFACE ${VST3_SDK}/public.sdk/source)

# Add our editor subdirectory (builds periodic_instruments_editor target)
add_subdirectory("${CMAKE_CURRENT_SOURCE_DIR}/vstgui")

# Output info for build.rs
message(STATUS "VSTGUI_SOURCE_DIR: ${VSTGUI_SOURCE_DIR}")
message(STATUS "VSTGUI_INCLUDE_DIR: ${VSTGUI_SOURCE_DIR}/lib/vstgui4")
message(STATUS "VST3_SDK: ${VST3_SDK}")

# Export for consumption by build.rs
configure_file(
    "${CMAKE_CURRENT_SOURCE_DIR}/vstgui-config.cmake.in"
    "${CMAKE_CURRENT_BINARY_DIR}/vstgui-config.cmake"
    @ONLY
)