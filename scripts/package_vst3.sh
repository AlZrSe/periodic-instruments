#!/usr/bin/env bash
# package_vst3.sh — Assemble Periodic Instruments VST3 bundle
# Usage: ./scripts/package_vst3.sh [--platform windows|linux] [--out-dir DIR]
# Output: <out-dir>/Periodic Instruments.vst3/

set -euo pipefail

SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
REPO_ROOT="$(cd "${SCRIPT_DIR}/.." && pwd)"

# Default values
PLATFORM="auto"
OUT_DIR="${REPO_ROOT}/target/release"
VERSION=""
PLUGIN_NAME="Periodic Instruments"
PLUGIN_VENDOR="AlZrSe"
# FUID from src/plugin/mod.rs: "periodicInstrume" (16 bytes)
PLUGIN_CLASS_ID="706572696F646963496E737472756D65"
PLUGIN_CATEGORY="Instrument|Synth"
VST3_SDK_PATH="${VST3_SDK:-}"

# Parse arguments
while [[ $# -gt 0 ]]; do
    case $1 in
        --platform)
            PLATFORM="$2"
            shift 2
            ;;
        --out-dir)
            OUT_DIR="$2"
            shift 2
            ;;
        --version)
            VERSION="$2"
            shift 2
            ;;
        --help)
            echo "Usage: $0 [--platform windows|linux|auto] [--out-dir DIR] [--version VER]"
            exit 0
            ;;
        *)
            echo "Unknown option: $1"
            exit 1
            ;;
    esac
done

# Auto-detect platform
if [[ "${PLATFORM}" == "auto" ]]; then
    case "$(uname -s)" in
        Linux*)     PLATFORM="linux" ;;
        Darwin*)    PLATFORM="macos" ;;
        CYGWIN*|MINGW*|MSYS*) PLATFORM="windows" ;;
        *)          echo "Cannot auto-detect platform; use --platform"; exit 1 ;;
    esac
fi

# Extract version from Cargo.toml if not provided
if [[ -z "${VERSION}" ]]; then
    VERSION=$(grep '^version = ' "${REPO_ROOT}/Cargo.toml" | head -1 | sed 's/.*"\(.*\)".*/\1/')
    if [[ -z "${VERSION}" ]]; then
        echo "Could not extract version from Cargo.toml"
        exit 1
    fi
fi

echo "=== Packaging VST3 for ${PLATFORM} ==="
echo "Version: ${VERSION}"
echo "Output: ${OUT_DIR}"

# Determine binary name and bundle layout
case "${PLATFORM}" in
    windows)
        BINARY_NAME="${PLUGIN_NAME}.vst3"
        BINARY_CARGO_NAME="periodic_instruments.dll"
        BINARY_SUBDIR="x86_64-win"
        ;;
    linux)
        BINARY_NAME="lib${PLUGIN_NAME// /}.so"
        BINARY_CARGO_NAME="libperiodic_instruments.so"
        BINARY_SUBDIR="x86_64-linux"
        ;;
    macos)
        BINARY_NAME="${PLUGIN_NAME}.vst3/Contents/MacOS/${PLUGIN_NAME}"
        BINARY_CARGO_NAME=""
        BINARY_SUBDIR="x86_64-mac"
        ;;
    *)
        echo "Unknown platform: ${PLATFORM}"
        exit 1
        ;;
esac

# Source binary path (from cargo build). Cargo names the artifact after the
# [lib] name in Cargo.toml (periodic_instruments), while the VST3 bundle uses
# the canonical plugin binary name (e.g. "Periodic Instruments.vst3", which
# is the PE DLL with the VST3 loader's expected `.vst3` extension).
CARGO_TARGET_DIR="${REPO_ROOT}/target/release"
SRC_BINARY="${CARGO_TARGET_DIR}/${BINARY_NAME}"
if [[ -n "${BINARY_CARGO_NAME}" && ! -f "${SRC_BINARY}" && -f "${CARGO_TARGET_DIR}/${BINARY_CARGO_NAME}" ]]; then
    SRC_BINARY="${CARGO_TARGET_DIR}/${BINARY_CARGO_NAME}"
fi

# Bundle destination
BUNDLE_DIR="${OUT_DIR}/${PLUGIN_NAME}.vst3"
CONTENTS_DIR="${BUNDLE_DIR}/Contents"
BIN_DIR="${CONTENTS_DIR}/${BINARY_SUBDIR}"
RES_DIR="${CONTENTS_DIR}/Resources"

echo "Source binary: ${SRC_BINARY}"
echo "Bundle dir: ${BUNDLE_DIR}"

# Verify source binary exists
if [[ ! -f "${SRC_BINARY}" ]]; then
    echo "ERROR: Source binary not found at ${SRC_BINARY}"
    echo "Run 'cargo build --release' first"
    exit 1
fi

# Clean and create bundle structure
rm -rf "${BUNDLE_DIR}"
mkdir -p "${BIN_DIR}"
mkdir -p "${RES_DIR}"

# Copy binary
if [[ "${PLATFORM}" == "macos" ]]; then
    # On macOS, the bundle IS the binary location
    cp -R "${SRC_BINARY%/*/*}"/* "${BUNDLE_DIR}/" 2>/dev/null || true
else
    cp "${SRC_BINARY}" "${BIN_DIR}/${BINARY_NAME}"
fi

# Generate moduleinfo.json
cat > "${RES_DIR}/moduleinfo.json" <<EOF
{
  "factoryInfo": {
    "vendor": "${PLUGIN_VENDOR}",
    "url": "https://github.com/AlZrSe/periodic-instruments",
    "email": "alzrse@users.noreply.github.com",
    "flags": "Unicode"
  },
  "classes": [
    {
      "cid": "${PLUGIN_CLASS_ID}",
      "name": "${PLUGIN_NAME}",
      "vendor": "${PLUGIN_VENDOR}",
      "version": "${VERSION}",
      "sdkVersion": "3.7.8",
      "category": "${PLUGIN_CATEGORY}",
      "classType": "Instrument",
      "subCategories": [
        "Instrument",
        "Synth"
      ],
      "description": "Periodic table synthesizer — 94 elemental voices from Hydrogen to Plutonium",
      "tags": [
        "synthesizer",
        "periodic table",
        "elemental"
      ]
    }
  ]
}
EOF

# Copy README and LICENSE if they exist
if [[ -f "${REPO_ROOT}/README.md" ]]; then
    cp "${REPO_ROOT}/README.md" "${RES_DIR}/"
fi
if [[ -f "${REPO_ROOT}/LICENSE" ]]; then
    cp "${REPO_ROOT}/LICENSE" "${RES_DIR}/"
fi

# Verify bundle
echo ""
echo "=== Bundle Structure ==="
find "${BUNDLE_DIR}" -type f | sort

echo ""
echo "=== moduleinfo.json ==="
cat "${RES_DIR}/moduleinfo.json"

# Verify JSON validity
if command -v jq &> /dev/null; then
    jq empty "${RES_DIR}/moduleinfo.json" && echo "JSON: VALID"
else
    python3 -m json.tool "${RES_DIR}/moduleinfo.json" > /dev/null && echo "JSON: VALID"
fi

# Verify binary exists and is non-zero
if [[ -f "${BIN_DIR}/${BINARY_NAME}" && -s "${BIN_DIR}/${BINARY_NAME}" ]]; then
    echo "Binary: PRESENT ($(stat -c%s "${BIN_DIR}/${BINARY_NAME}" 2>/dev/null || stat -f%z "${BIN_DIR}/${BINARY_NAME}") bytes)"
else
    echo "WARNING: Binary not found or empty at ${BIN_DIR}/${BINARY_NAME}"
fi

echo ""
echo "=== Packaging complete ==="
echo "Bundle: ${BUNDLE_DIR}"