# VSTGUI4 CMake configuration for Periodic Instruments
# This CMakeLists.txt fetches and builds VSTGUI4 as a static library

cmake_minimum_required(VERSION 3.20)
project(PeriodicInstrumentsVSTGUI LANGUAGES CXX)

# VSTGUI version to fetch
set(VSTGUI_VERSION "4.10")
set(VSTGUI_GIT_URL "https://github.com/steinbergmedia/vstgui.git")
set(VSTGUI_GIT_TAG "v${VSTGUI_VERSION}")

# Fetch VSTGUI via FetchContent
include(FetchContent)

FetchContent_Declare(
    vstgui
    GIT_REPOSITORY ${VSTGUI_GIT_URL}
    GIT_TAG ${VSTGUI_GIT_TAG}
    GIT_SHALLOW TRUE
)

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

# Make VSTGUI available
FetchContent_MakeAvailable(vstgui)

# VSTGUI provides imported targets:
# - vstgui::vstgui (main library)
# - vstgui::vstgui_base (base library)
# - vstgui::vstgui_uidescription (UI description)
# - vstgui::vstgui_animation (animation)

# Create a convenience alias for our plugin to link against
add_library(vstgui_static INTERFACE IMPORTED)
set_target_properties(vstgui_static PROPERTIES
    INTERFACE_LINK_LIBRARIES "vstgui::vstgui;vstgui::vstgui_base"
    INTERFACE_INCLUDE_DIRECTORIES "${vstgui_SOURCE_DIR}/lib/vstgui4"
)

# Output the VSTGUI include directory for build.rs to use
message(STATUS "VSTGUI_SOURCE_DIR: ${vstgui_SOURCE_DIR}")
message(STATUS "VSTGUI_INCLUDE_DIR: ${vstgui_SOURCE_DIR}/lib/vstgui4")

# Also make VST3 SDK path available if set
if(VST3_SDK)
    message(STATUS "VST3_SDK: ${VST3_SDK}")
    target_include_directories(vstgui_static INTERFACE ${VST3_SDK}/public.sdk/source)
endif()

# Export for consumption by build.rs
# We'll write a config file that build.rs can read
configure_file(
    "${CMAKE_CURRENT_BINARY_DIR}/vstgui-config.cmake.in"
    "${CMAKE_CURRENT_BINARY_DIR}/vstgui-config.cmake"
    @ONLY
)