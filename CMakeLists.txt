# VSTGUI4 CMake configuration for Periodic Instruments
# This CMakeLists.txt fetches and builds VSTGUI4 as a static library

cmake_minimum_required(VERSION 3.20)
project(PeriodicInstrumentsVSTGUI LANGUAGES CXX)

# VSTGUI version from submodule
set(VSTGUI_VERSION "4.10")

# Use VSTGUI from git submodule
set(VSTGUI_SOURCE_DIR "${CMAKE_CURRENT_SOURCE_DIR}/vstgui_src")

# Disable VSTGUI features we don't need
set(VSTGUI_ENABLE_SAMPLES OFF)
set(VSTGUI_ENABLE_TESTS OFF)
set(VSTGUI_ENABLE_IOS OFF)
set(VSTGUI_ENABLE_VST3 ON)
set(VSTGUI_ENABLE_WEBVIEW OFF)

# Set C++ standard
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Build as static library
set(BUILD_SHARED_LIBS OFF)

# Platform-specific settings
if(WIN32)
    # Windows: static runtime to avoid CRT conflicts
    set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
    # High DPI awareness
    add_compile_definitions(VSTGUI_WIN32_DPI_AWARE=1)
elseif(APPLE)
    # macOS: universal binary support handled by build script
    set(CMAKE_OSX_ARCHITECTURES "x86_64;arm64" CACHE STRING "Architectures" FORCE)
    set(CMAKE_MACOSX_RPATH ON)
endif()

# Use VST3 SDK from git submodule if not provided externally
if(NOT VST3_SDK)
    set(VST3_SDK "${CMAKE_CURRENT_SOURCE_DIR}/vst3sdk")
    message(STATUS "Using VST3 SDK from submodule: ${VST3_SDK}")
else()
    message(STATUS "Using VST3 SDK from external: ${VST3_SDK}")
endif()

# Add VST3 SDK include directory
target_include_directories(vstgui_static INTERFACE ${VST3_SDK}/public.sdk/source)

# Disable VSTGUI features we don't need
set(VSTGUI_ENABLE_SAMPLES OFF)
set(VSTGUI_ENABLE_TESTS OFF)
set(VSTGUI_ENABLE_IOS OFF)
set(VSTGUI_ENABLE_VST3 ON)
set(VSTGUI_ENABLE_WEBVIEW OFF)

# Set C++ standard
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Build as static library
set(BUILD_SHARED_LIBS OFF)

# Platform-specific settings
if(WIN32)
    # Windows: static runtime to avoid CRT conflicts
    set(CMAKE_MSVC_RUNTIME_LIBRARY "MultiThreaded$<$<CONFIG:Debug>:Debug>")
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

# Output the VSTGUI include directory for build.rs to use
message(STATUS "VSTGUI_SOURCE_DIR: ${VSTGUI_SOURCE_DIR}")
message(STATUS "VSTGUI_INCLUDE_DIR: ${VSTGUI_SOURCE_DIR}/lib/vstgui4")
message(STATUS "VST3_SDK: ${VST3_SDK}")

# Export for consumption by build.rs
configure_file(
    "${CMAKE_CURRENT_BINARY_DIR}/vstgui-config.cmake.in"
    "${CMAKE_CURRENT_BINARY_DIR}/vstgui-config.cmake"
    @ONLY
)