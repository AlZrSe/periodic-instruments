# VSTGUI Editor CMake configuration
# Builds the C++ editor code that wraps VSTGUI

cmake_minimum_required(VERSION 3.20)

# Note: This is included as a subdirectory, so no project() call needed
# The parent project is PeriodicInstrumentsVSTGUI

# Set C++ standard
set(CMAKE_CXX_STANDARD 17)
set(CMAKE_CXX_STANDARD_REQUIRED ON)
set(CMAKE_CXX_EXTENSIONS OFF)

# Build as static library
set(BUILD_SHARED_LIBS OFF)

# Platform-specific settings
if(WIN32)
    add_compile_definitions(VSTGUI_WIN32_DPI_AWARE=1)
    add_compile_definitions(_CRT_SECURE_NO_WARNINGS)
elseif(APPLE)
    set(CMAKE_MACOSX_RPATH ON)
endif()

# Source files
set(EDITOR_SOURCES
    editor.cpp
    periodic_table_view.cpp
    knob_control.cpp
    element_detail_view.cpp
    preset_browser_view.cpp
    settings_view.cpp
    parameter_sync.cpp
)

# Headers
set(EDITOR_HEADERS
    editor.h
    periodic_table_view.h
    knob_control.h
    element_detail_view.h
    preset_browser_view.h
    settings_view.h
    parameter_sync.h
)

# Create static library
add_library(periodic_instruments_editor STATIC ${EDITOR_SOURCES} ${EDITOR_HEADERS})

# CRITICAL: use the exact same compile definitions as the VSTGUI library itself.
# VSTGUI applies these PRIVATE to its own target, so they don't propagate through
# target_link_libraries. Mismatched definitions (DEBUG/NDEBUG, VSTGUI_LIVE_EDITING,
# VSTGUI_ENABLE_DEPRECATED_METHODS, ...) change class layouts and vtables between
# vstgui.lib and this library, which causes crashes at runtime.
# VSTGUI_COMPILE_DEFINITIONS is a global cache variable (starts with the PRIVATE keyword).
if(DEFINED VSTGUI_COMPILE_DEFINITIONS)
    target_compile_definitions(periodic_instruments_editor ${VSTGUI_COMPILE_DEFINITIONS})
endif()
# Match VSTGUI's global compiler flags for correct UTF-8 literals and conformance
if(MSVC)
    target_compile_options(periodic_instruments_editor PRIVATE /utf-8 /Zc:__cplusplus /permissive-)
endif()

# Include VSTGUI headers
# VSTGUI headers are at ${VST3_SDK}/vstgui4/vstgui/lib/
target_include_directories(periodic_instruments_editor PRIVATE
    ${VST3_SDK}/vstgui4/vstgui/lib
    ${CMAKE_CURRENT_SOURCE_DIR}
)

# Link against VSTGUI (targets from SDK: vstgui and vstgui_uidescription)
target_link_libraries(periodic_instruments_editor PRIVATE
    vstgui
    vstgui_uidescription
)

# Platform-specific libraries
if(WIN32)
    target_link_libraries(periodic_instruments_editor PRIVATE
        user32
        gdi32
        ole32
        oleaut32
        uuid
    )
elseif(APPLE)
    target_link_libraries(periodic_instruments_editor PRIVATE
        "-framework Cocoa"
        "-framework CoreGraphics"
        "-framework QuartzCore"
        "-framework Metal"
        "-framework Foundation"
    )
elseif(UNIX)
    target_link_libraries(periodic_instruments_editor PRIVATE
        X11
        Xext
        dl
        pthread
    )
endif()

# Set output directory to be near the Rust build output.
# build.rs passes PERIODIC_EDITOR_OUTPUT_DIR explicitly (the Cargo target
# profile dir, e.g. <target>/Release). Do NOT use ${CMAKE_CFG_INTDIR} here:
# with the Visual Studio generator CMake already appends the configuration
# subdir, so "${CMAKE_BINARY_DIR}/../../target/${CMAKE_CFG_INTDIR}"
# landed the .lib in <target>/target/<config>/<config>, which build.rs
# never searched -> LNK1181: cannot open input file
# "periodic_instruments_editor.lib".
# Fallback: <source>/../.. from the CMake binary dir
# (<target>/vstgui_build/<profile> -> <target>).
if(DEFINED PERIODIC_EDITOR_OUTPUT_DIR AND PERIODIC_EDITOR_OUTPUT_DIR)
    set(_pio_editor_out "${PERIODIC_EDITOR_OUTPUT_DIR}")
else()
    set(_pio_editor_out "${CMAKE_BINARY_DIR}/../..")
endif()
set_target_properties(periodic_instruments_editor PROPERTIES
    ARCHIVE_OUTPUT_DIRECTORY "${_pio_editor_out}"
    LIBRARY_OUTPUT_DIRECTORY "${_pio_editor_out}"
    RUNTIME_OUTPUT_DIRECTORY "${_pio_editor_out}"
)

# Install target (optional, for CI)
install(TARGETS periodic_instruments_editor
    ARCHIVE DESTINATION lib
    LIBRARY DESTINATION lib
    RUNTIME DESTINATION bin
)