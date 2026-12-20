#!/usr/bin/env pwsh
<#
.SYNOPSIS
    Assembles the Periodic Instruments VST3 bundle for Windows.

.DESCRIPTION
    Copies the release binary, generates moduleinfo.json from plugin constants,
    and creates the correct VST3 bundle layout.

.PARAMETER Platform
    Target platform: 'windows', 'linux', 'macos', or 'auto' (default).

.PARAMETER OutDir
    Output directory for the bundle (default: target/release).

.PARAMETER Version
    Plugin version (default: read from Cargo.toml).

.EXAMPLE
    .\scripts\package_vst3.ps1

.EXAMPLE
    .\scripts\package_vst3.ps1 -Platform windows -OutDir .\artifacts -Version 0.1.0
#>

[CmdletBinding()]
param(
    [ValidateSet('windows', 'linux', 'macos', 'auto')]
    [string]$Platform = 'auto',

    [string]$OutDir = "$PSScriptRoot\..\target\release",

    [string]$Version = ''
)

$ErrorActionPreference = 'Stop'
$ScriptDir = Split-Path -Parent $MyInvocation.MyCommand.Definition
$RepoRoot = Resolve-Path "$ScriptDir\.."

# Plugin metadata (must match src/plugin/mod.rs)
$PluginName = "Periodic Instruments"
$PluginVendor = "AlZrSe"
# FUID from src/plugin/mod.rs: "periodicInstrume" (16 bytes)
$PluginClassId = "706572696F646963496E737472756D65"
$PluginCategory = "Instrument|Synth"

# Auto-detect platform
if ($Platform -eq 'auto') {
    if ($IsWindows) { $Platform = 'windows' }
    elseif ($IsLinux) { $Platform = 'linux' }
    elseif ($IsMacOS) { $Platform = 'macos' }
    else { throw "Cannot auto-detect platform; use -Platform" }
}

# Extract version from Cargo.toml if not provided
if (-not $Version) {
    $CargoToml = Get-Content "$RepoRoot\Cargo.toml" -Raw
    if ($CargoToml -match '^version\s*=\s*"([^"]+)"'m) {
        $Version = $matches[1]
    } else {
        throw "Could not extract version from Cargo.toml"
    }
}

Write-Host "=== Packaging VST3 for $Platform ===" -ForegroundColor Cyan
Write-Host "Version: $Version"
Write-Host "Output: $OutDir"

# Determine binary name and bundle layout
switch ($Platform) {
    'windows' {
        # VST3 on Windows expects a PE DLL with the `.vst3` extension inside
        # Contents/x86_64-win.
        $BinaryName = "$PluginName.vst3"
        $BinaryCargoName = "periodic_instruments.dll"
        $BinarySubdir = "x86_64-win"
    }
    'linux' {
        $BinaryName = "lib$($PluginName.Replace(' ', '')).so"
        $BinaryCargoName = "libperiodic_instruments.so"
        $BinarySubdir = "x86_64-linux"
    }
    'macos' {
        $BinaryName = "$PluginName.vst3/Contents/MacOS/$PluginName"
        $BinaryCargoName = ""
        $BinarySubdir = "x86_64-mac"
    }
    default { throw "Unknown platform: $Platform" }
}

# Source binary path. Cargo names the artifact after the [lib] name in
# Cargo.toml (periodic_instruments), while the VST3 bundle uses the canonical
# plugin binary name (e.g. "Periodic Instruments.vst3").
$CargoTargetDir = "$RepoRoot\target\release"
$SrcBinary = "$CargoTargetDir\$BinaryName"
if ($BinaryCargoName -and -not (Test-Path $SrcBinary) -and (Test-Path "$CargoTargetDir\$BinaryCargoName")) {
    $SrcBinary = "$CargoTargetDir\$BinaryCargoName"
}

# Bundle destination
$BundleDir = Join-Path $OutDir "$PluginName.vst3"
$ContentsDir = Join-Path $BundleDir "Contents"
$BinDir = Join-Path $ContentsDir $BinarySubdir
$ResDir = Join-Path $ContentsDir "Resources"

Write-Host "Source binary: $SrcBinary"
Write-Host "Bundle dir: $BundleDir"

# Verify source binary exists
if (-not (Test-Path $SrcBinary)) {
    Write-Error "Source binary not found at $SrcBinary"
    Write-Host "Run 'cargo build --release' first"
    exit 1
}

# Clean and create bundle structure
if (Test-Path $BundleDir) { Remove-Item $BundleDir -Recurse -Force }
New-Item -ItemType Directory -Path $BinDir | Out-Null
New-Item -ItemType Directory -Path $ResDir | Out-Null

# Copy binary
if ($Platform -eq 'macos') {
    # On macOS the bundle structure is different
    Copy-Item "$(Split-Path $SrcBinary)\*" $BundleDir -Recurse -Force
} else {
    Copy-Item $SrcBinary (Join-Path $BinDir $BinaryName) -Force
}

# Generate moduleinfo.json
$ModuleInfo = @{
    factoryInfo = @{
        vendor = $PluginVendor
        url    = "https://github.com/AlZrSe/periodic-instruments"
        email  = "alzrse@users.noreply.github.com"
        flags  = "Unicode"
    }
    classes = @(
        @{
            cid           = $PluginClassId
            name          = $PluginName
            vendor        = $PluginVendor
            version       = $Version
            sdkVersion    = "3.7.8"
            category      = $PluginCategory
            classType     = "Instrument"
            subCategories = @("Instrument", "Synth")
            description   = "Periodic table synthesizer — 94 elemental voices from Hydrogen to Plutonium"
            tags          = @("synthesizer", "periodic table", "elemental")
        }
    )
}

$ModuleInfoJson = $ModuleInfo | ConvertTo-Json -Depth 5
$ModuleInfoJson | Set-Content -Path (Join-Path $ResDir "moduleinfo.json") -Encoding UTF8

# Copy README and LICENSE
if (Test-Path "$RepoRoot\README.md") {
    Copy-Item "$RepoRoot\README.md" $ResDir -Force
}
if (Test-Path "$RepoRoot\LICENSE") {
    Copy-Item "$RepoRoot\LICENSE" $ResDir -Force
}

# Verify bundle
Write-Host ""
Write-Host "=== Bundle Structure ===" -ForegroundColor Cyan
Get-ChildItem $BundleDir -Recurse -File | Sort-Object FullName | ForEach-Object {
    Write-Host "  $($_.FullName.Substring($BundleDir.Length + 1))"
}

Write-Host ""
Write-Host "=== moduleinfo.json ===" -ForegroundColor Cyan
Get-Content (Join-Path $ResDir "moduleinfo.json") -Raw

# Validate JSON
try {
    $ModuleInfoJson | ConvertFrom-Json | Out-Null
    Write-Host "JSON: VALID" -ForegroundColor Green
} catch {
    Write-Error "JSON: INVALID - $_"
    exit 1
}

# Verify binary
$BinaryPath = Join-Path $BinDir $BinaryName
if (Test-Path $BinaryPath) {
    $Size = (Get-Item $BinaryPath).Length
    Write-Host "Binary: PRESENT ($Size bytes)" -ForegroundColor Green
} else {
    Write-Warning "Binary not found at $BinaryPath"
}

Write-Host ""
Write-Host "=== Packaging complete ===" -ForegroundColor Cyan
Write-Host "Bundle: $BundleDir"