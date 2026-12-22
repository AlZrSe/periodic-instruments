//! User presets — file I/O, sandboxing, and index management
//!
//! All file operations happen on the host/UI thread. The audio thread
//! never performs file I/O — it only receives parameter change events
//! via the lock-free queue.

use crate::core::patch::Patch;
use crate::elements::registry::ElementRegistry;
use crate::elements::spec::ElementSpec;
use crate::presets::factory;
use crate::presets::model::{Preset, PresetIndex, PresetIndexEntry, PresetMetadata};
use directories::ProjectDirs;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::UNIX_EPOCH;
use thiserror::Error;

/// Maximum allowed preset file size (10 MB)
const MAX_PRESET_FILE_SIZE: u64 = 10 * 1024 * 1024;

/// Maximum preset file name length
const MAX_FILE_NAME_LENGTH: usize = 255;

/// Preset directory name
const PRESET_DIR_NAME: &str = "Presets";

/// Index file name
const INDEX_FILE_NAME: &str = "presets_index.json";

/// Error types for user preset operations
#[derive(Debug, Error)]
pub enum UserPresetError {
    #[error("I/O error: {0}")]
    Io(#[from] std::io::Error),
    #[error("Serialization error: {0}")]
    Serde(#[from] serde_json::Error),
    #[error("Time error: {0}")]
    Time(#[from] std::time::SystemTimeError),
    #[error("Invalid path: {0}")]
    InvalidPath(String),
    #[error("Invalid filename: {0}")]
    InvalidFilename(String),
    #[error("Preset not found: {0}")]
    NotFound(String),
    #[error("Preset already exists: {0}")]
    AlreadyExists(String),
    #[error("Path validation failed: {0}")]
    ValidationFailed(String),
    #[error("Index error: {0}")]
    IndexError(String),
}

/// User preset manager — handles all file I/O operations
pub struct UserPresetManager {
    /// Root preset directory (sandboxed)
    preset_dir: PathBuf,
    /// Index file path
    index_path: PathBuf,
    /// Cached index (loaded on demand)
    index: Option<PresetIndex>,
}

impl UserPresetManager {
    /// Create a new user preset manager
    ///
    /// Resolves the platform-appropriate preset directory:
    /// - Windows: `%APPDATA%\PeriodicInstruments\Presets`
    /// - macOS: `~/Library/Application Support/PeriodicInstruments\Presets`
    /// - Linux: `~/.local/share/PeriodicInstruments/Presets`
    pub fn new() -> Result<Self, UserPresetError> {
        let preset_dir = Self::resolve_preset_dir()?;
        let index_path = preset_dir.join(INDEX_FILE_NAME);

        // Create directory if it doesn't exist
        fs::create_dir_all(&preset_dir)?;

        Ok(Self {
            preset_dir,
            index_path,
            index: None,
        })
    }

    /// Resolve the platform-specific preset directory
    fn resolve_preset_dir() -> Result<PathBuf, UserPresetError> {
        let proj_dirs = ProjectDirs::from("com", "PeriodicInstruments", "PeriodicInstruments")
            .ok_or_else(|| {
                UserPresetError::InvalidPath("Could not determine platform directories".to_string())
            })?;

        // Use data directory for cross-platform consistency
        // On Windows: %APPDATA%\PeriodicInstruments\Presets
        // On macOS: ~/Library/Application Support/PeriodicInstruments/Presets
        // On Linux: ~/.local/share/PeriodicInstruments/Presets
        let data_dir = proj_dirs.data_dir();
        Ok(data_dir.join(PRESET_DIR_NAME))
    }

    /// Get the preset directory path
    pub fn preset_dir(&self) -> &Path {
        &self.preset_dir
    }

    /// Load or rebuild the preset index
    pub fn load_index(&mut self) -> Result<&PresetIndex, UserPresetError> {
        if self.index.is_none() {
            self.index = Some(self.load_or_rebuild_index()?);
        }
        Ok(self.index.as_ref().unwrap())
    }

    /// Force rebuild the index from disk
    pub fn rebuild_index(&mut self) -> Result<&PresetIndex, UserPresetError> {
        self.index = Some(self.scan_and_build_index()?);
        self.save_index()?;
        Ok(self.index.as_ref().unwrap())
    }

    /// Load index from file or rebuild if missing/corrupt
    fn load_or_rebuild_index(&mut self) -> Result<PresetIndex, UserPresetError> {
        if self.index_path.exists() {
            match self.load_index_file() {
                Ok(index) => return Ok(index),
                Err(e) => {
                    #[cfg(debug_assertions)]
                    eprintln!("Failed to load preset index, rebuilding: {}", e);
                }
            }
        }
        self.scan_and_build_index()
    }

    /// Load index from JSON file
    fn load_index_file(&self) -> Result<PresetIndex, UserPresetError> {
        let json = fs::read_to_string(&self.index_path)?;
        let index: PresetIndex = serde_json::from_str(&json)?;
        Ok(index)
    }

    /// Save index to JSON file
    fn save_index(&self) -> Result<(), UserPresetError> {
        if let Some(index) = &self.index {
            let json = serde_json::to_string_pretty(index)?;
            fs::write(&self.index_path, json)?;
        }
        Ok(())
    }

    /// Scan preset directory and build index from scratch
    fn scan_and_build_index(&self) -> Result<PresetIndex, UserPresetError> {
        let mut index = PresetIndex::new();

        // Add factory presets to index
        for entry in factory::factory_preset_index_entries() {
            index.upsert(entry);
        }

        // Scan user preset files
        if self.preset_dir.exists() {
            for entry in fs::read_dir(&self.preset_dir)? {
                let entry = entry?;
                let path = entry.path();

                // Only process .json files (skip index file)
                if path.extension().and_then(|s| s.to_str()) == Some("json")
                    && path.file_name().and_then(|s| s.to_str()) != Some(INDEX_FILE_NAME)
                {
                    if let Ok(preset_entry) = self.index_preset_file(&path) {
                        index.upsert(preset_entry);
                    }
                }
            }
        }

        Ok(index)
    }

    /// Index a single preset file (metadata only, no full patch loading)
    fn index_preset_file(&self, path: &Path) -> Result<PresetIndexEntry, UserPresetError> {
        let file_name = path
            .file_stem()
            .and_then(|s| s.to_str())
            .ok_or_else(|| UserPresetError::InvalidFilename("Invalid file name".to_string()))?
            .to_string();

        // Check file size
        let metadata = fs::metadata(path)?;
        if metadata.len() > MAX_PRESET_FILE_SIZE {
            return Err(UserPresetError::ValidationFailed(format!(
                "Preset file too large: {} bytes",
                metadata.len()
            )));
        }

        // Read and parse JSON (metadata only)
        let json = fs::read_to_string(path)?;
        let preset: Preset = serde_json::from_str(&json)?;

        // Validate preset
        if preset.patch.element_atomic_number < 1 || preset.patch.element_atomic_number > 94 {
            return Err(UserPresetError::ValidationFailed(
                "Invalid element atomic number".to_string(),
            ));
        }

        // Get element spec for metadata
        let spec = ElementRegistry::get(preset.patch.element_atomic_number)
            .ok_or_else(|| UserPresetError::ValidationFailed("Unknown element".to_string()))?;

        let mut preset_metadata = PresetMetadata::from_patch(&preset.patch, spec, false);
        preset_metadata.modified_timestamp =
            metadata.modified()?.duration_since(UNIX_EPOCH)?.as_secs();
        preset_metadata.file_size = metadata.len();

        Ok(PresetIndexEntry {
            file_name,
            metadata: preset_metadata,
            schema_version: preset.schema_version,
        })
    }

    /// Save a user preset
    ///
    /// Returns the file name (without extension) on success.
    pub fn save_preset(
        &mut self,
        preset: &Preset,
        overwrite: bool,
    ) -> Result<String, UserPresetError> {
        // Sanitize file name from preset name
        let file_name = Self::sanitize_file_name(preset.name())?;
        let file_path = self.preset_dir.join(format!("{}.json", file_name));

        // Check for existing file
        if file_path.exists() && !overwrite {
            return Err(UserPresetError::AlreadyExists(
                "Preset with this name already exists".to_string(),
            ));
        }

        // Serialize full preset to JSON
        let json = preset.to_json()?;

        // Write to file (atomic write via temp file + rename)
        let temp_path = self.preset_dir.join(format!("{}.json.tmp", file_name));
        fs::write(&temp_path, json)?;
        fs::rename(&temp_path, &file_path)?;

        // Update index
        self.load_index()?; // Ensure index is loaded
        if let Some(index) = &mut self.index {
            let metadata = fs::metadata(&file_path)?;
            let mut preset_metadata = preset.metadata.clone().unwrap_or_else(|| {
                let spec = ElementRegistry::get(preset.patch.element_atomic_number).unwrap();
                PresetMetadata::from_patch(&preset.patch, spec, false)
            });
            preset_metadata.modified_timestamp =
                metadata.modified()?.duration_since(UNIX_EPOCH)?.as_secs();
            preset_metadata.file_size = metadata.len();

            index.upsert(PresetIndexEntry {
                file_name: file_name.clone(),
                metadata: preset_metadata,
                schema_version: preset.schema_version,
            });
            self.save_index()?;
        }

        Ok(file_name)
    }

    /// Load a user preset by file name (without extension)
    pub fn load_preset(&mut self, file_name: &str) -> Result<Preset, UserPresetError> {
        // Validate file name (no path traversal)
        Self::validate_file_name(file_name)?;

        let file_path = self.preset_dir.join(format!("{}.json", file_name));

        // Check file exists and is within sandbox
        if !file_path.exists() {
            return Err(UserPresetError::NotFound(
                "Preset file not found".to_string(),
            ));
        }
        Self::ensure_within_sandbox(&file_path, &self.preset_dir)?;

        // Check file size - handle potential race condition on Windows where file might be renamed
        let metadata = match fs::metadata(&file_path) {
            Ok(m) => m,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(UserPresetError::NotFound(
                    "Preset file not found".to_string(),
                ));
            }
            Err(e) => return Err(UserPresetError::Io(e)),
        };
        if metadata.len() > MAX_PRESET_FILE_SIZE {
            return Err(UserPresetError::ValidationFailed(
                "Preset file too large".to_string(),
            ));
        }

        // Read and parse - handle potential race condition on Windows
        let json = match fs::read_to_string(&file_path) {
            Ok(s) => s,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => {
                return Err(UserPresetError::NotFound(
                    "Preset file not found".to_string(),
                ));
            }
            Err(e) => return Err(UserPresetError::Io(e)),
        };
        let mut preset = Preset::from_json(&json)?;

        // Update metadata with file info - handle potential race condition
        if let Some(meta) = &mut preset.metadata {
            meta.modified_timestamp = match metadata.modified() {
                Ok(t) => t.duration_since(UNIX_EPOCH).unwrap_or_default().as_secs(),
                Err(_) => 0,
            };
            meta.file_size = metadata.len();
        }

        Ok(preset)
    }

    /// Delete a user preset
    pub fn delete_preset(&mut self, file_name: &str) -> Result<(), UserPresetError> {
        // Validate file name
        Self::validate_file_name(file_name)?;

        let file_path = self.preset_dir.join(format!("{}.json", file_name));

        // Check file exists and is within sandbox
        if !file_path.exists() {
            return Err(UserPresetError::NotFound(
                "Preset file not found".to_string(),
            ));
        }
        Self::ensure_within_sandbox(&file_path, &self.preset_dir)?;

        // Delete file
        fs::remove_file(&file_path)?;

        // Update index
        self.load_index()?;
        if let Some(index) = &mut self.index {
            index.remove(file_name);
            self.save_index()?;
        }

        Ok(())
    }

    /// Rename a user preset
    pub fn rename_preset(
        &mut self,
        old_file_name: &str,
        new_name: &str,
    ) -> Result<String, UserPresetError> {
        // Validate old file name
        Self::validate_file_name(old_file_name)?;

        // Sanitize new name
        let new_file_name = Self::sanitize_file_name(new_name)?;

        let old_path = self.preset_dir.join(format!("{}.json", old_file_name));
        let new_path = self.preset_dir.join(format!("{}.json", new_file_name));

        // Check old exists and new doesn't
        if !old_path.exists() {
            return Err(UserPresetError::NotFound(
                "Source preset not found".to_string(),
            ));
        }
        if new_path.exists() {
            return Err(UserPresetError::AlreadyExists(
                "Destination preset already exists".to_string(),
            ));
        }
        Self::ensure_within_sandbox(&old_path, &self.preset_dir)?;
        Self::ensure_within_sandbox(&new_path, &self.preset_dir)?;

        // Rename file - use copy + remove on Windows to avoid file locking issues
        #[cfg(windows)]
        {
            fs::copy(&old_path, &new_path)?;
            fs::remove_file(&old_path)?;
        }
        #[cfg(not(windows))]
        {
            fs::rename(&old_path, &new_path)?;
        }

        // Update the preset name in the JSON file
        {
            let mut preset = Preset::from_json(&fs::read_to_string(&new_path)?)?;
            preset.patch.name = new_name.to_string();
            let json = preset.to_json()?;
            fs::write(&new_path, json)?;
        }

        // Update index
        self.load_index()?;
        if let Some(index) = &mut self.index {
            if let Some(mut entry) = index.remove(old_file_name) {
                entry.file_name = new_file_name.clone();
                entry.metadata.name = new_name.to_string();
                // Update modified timestamp
                let metadata = fs::metadata(&new_path)?;
                entry.metadata.modified_timestamp =
                    metadata.modified()?.duration_since(UNIX_EPOCH)?.as_secs();
                entry.metadata.file_size = metadata.len();
                index.upsert(entry);
                self.save_index()?;
            }
        }

        Ok(new_file_name)
    }

    /// Duplicate a user preset
    pub fn duplicate_preset(
        &mut self,
        file_name: &str,
        new_name: &str,
    ) -> Result<String, UserPresetError> {
        let preset = self.load_preset(file_name)?;
        let mut new_preset = preset;
        new_preset.patch.name = new_name.to_string();
        self.save_preset(&new_preset, false)
    }

    /// List all user preset file names (without extension)
    pub fn list_user_presets(&mut self) -> Result<Vec<String>, UserPresetError> {
        self.load_index()?;
        let index = self.index.as_ref().unwrap();
        Ok(index
            .filter_by_factory(false)
            .into_iter()
            .map(|e| e.file_name.clone())
            .collect())
    }

    /// Check if a user preset exists
    pub fn preset_exists(&self, file_name: &str) -> bool {
        let preset_path = self.preset_dir.join(format!("{}.json", file_name));
        preset_path.exists()
    }

    /// Get a unique filename by appending a number if needed
    pub fn get_unique_filename(&self, base: &str) -> Result<String, UserPresetError> {
        let mut candidate = base.to_string();
        let mut counter = 1;

        while self.preset_exists(&candidate) {
            candidate = format!("{} ({})", base, counter);
            counter += 1;
            if counter > 10000 {
                return Err(UserPresetError::ValidationFailed(
                    "Too many files with similar names".to_string(),
                ));
            }
        }

        Ok(candidate)
    }

    /// Sanitize a preset name into a valid file name
    pub fn sanitize_file_name(name: &str) -> Result<String, UserPresetError> {
        if name.is_empty() {
            return Err(UserPresetError::InvalidFilename(
                "Preset name cannot be empty".to_string(),
            ));
        }

        // Allow alphanumeric, spaces, hyphens, underscores
        let sanitized: String = name
            .chars()
            .map(|c| {
                if c.is_ascii_alphanumeric() || c == ' ' || c == '-' || c == '_' {
                    c
                } else {
                    '_'
                }
            })
            .collect();

        // Trim and collapse whitespace
        let sanitized = sanitized.split_whitespace().collect::<Vec<_>>().join(" ");

        if sanitized.is_empty() {
            return Err(UserPresetError::InvalidFilename(
                "Preset name results in empty file name".to_string(),
            ));
        }

        if sanitized.len() > MAX_FILE_NAME_LENGTH {
            return Err(UserPresetError::InvalidFilename(
                "Preset name too long".to_string(),
            ));
        }

        // Check for reserved names (Windows)
        let reserved = [
            "CON", "PRN", "AUX", "NUL", "COM1", "COM2", "COM3", "COM4", "COM5", "COM6", "COM7",
            "COM8", "COM9", "LPT1", "LPT2", "LPT3", "LPT4", "LPT5", "LPT6", "LPT7", "LPT8", "LPT9",
        ];
        let upper = sanitized.to_uppercase();
        if reserved.contains(&upper.as_str()) {
            return Err(UserPresetError::InvalidFilename(
                "Preset name is reserved".to_string(),
            ));
        }

        Ok(sanitized)
    }

    /// Validate a file name for path traversal attacks
    fn validate_file_name(file_name: &str) -> Result<(), UserPresetError> {
        if file_name.is_empty() {
            return Err(UserPresetError::InvalidFilename(
                "Empty file name".to_string(),
            ));
        }

        // No path separators
        if file_name.contains('/') || file_name.contains('\\') {
            return Err(UserPresetError::ValidationFailed(
                "Path separators not allowed".to_string(),
            ));
        }

        // No parent directory references
        if file_name.contains("..") {
            return Err(UserPresetError::ValidationFailed(
                "Parent directory references not allowed".to_string(),
            ));
        }

        // No absolute paths
        if Path::new(file_name).is_absolute() {
            return Err(UserPresetError::ValidationFailed(
                "Absolute paths not allowed".to_string(),
            ));
        }

        // No control characters
        if file_name.chars().any(|c| c.is_control()) {
            return Err(UserPresetError::ValidationFailed(
                "Control characters not allowed".to_string(),
            ));
        }

        Ok(())
    }

    /// Ensure a path is within the sandbox directory
    fn ensure_within_sandbox(path: &Path, sandbox: &Path) -> Result<(), UserPresetError> {
        // For paths that may not exist yet (e.g., destination of a rename),
        // canonicalize the parent directory and check if the path would be within sandbox
        let canonical_sandbox = sandbox.canonicalize()?;

        // Try to canonicalize the path itself first (for existing files)
        let canonical_path = match path.canonicalize() {
            Ok(p) => p,
            Err(_) => {
                // Path doesn't exist - canonicalize parent and append the file name
                let parent = path.parent().ok_or_else(|| {
                    UserPresetError::ValidationFailed("Path has no parent".to_string())
                })?;
                let canonical_parent = parent.canonicalize()?;
                canonical_parent.join(path.file_name().ok_or_else(|| {
                    UserPresetError::ValidationFailed("Path has no file name".to_string())
                })?)
            }
        };

        if !canonical_path.starts_with(&canonical_sandbox) {
            return Err(UserPresetError::ValidationFailed(
                "Path traversal attempt detected".to_string(),
            ));
        }

        Ok(())
    }
}

impl Default for UserPresetManager {
    fn default() -> Self {
        Self::new().expect("Failed to create UserPresetManager")
    }
}

// Module-level free functions for easy access without managing UserPresetManager directly

/// Get the user preset directory
pub fn get_user_preset_dir() -> Result<PathBuf, UserPresetError> {
    UserPresetManager::new().map(|m| m.preset_dir().to_path_buf())
}

/// Get the index file path
pub fn get_index_path() -> Result<PathBuf, UserPresetError> {
    Ok(get_user_preset_dir()?.join(INDEX_FILE_NAME))
}

/// Load the preset index from disk
pub fn load_index() -> Result<PresetIndex, UserPresetError> {
    let mut manager = UserPresetManager::new()?;
    Ok(manager.load_index()?.clone())
}

/// Save the preset index to disk
pub fn save_index() -> Result<(), UserPresetError> {
    let manager = UserPresetManager::new()?;
    manager.save_index()
}

/// Rebuild the entire index from all preset files (factory + user)
pub fn rebuild_index() -> Result<PresetIndex, UserPresetError> {
    let mut manager = UserPresetManager::new()?;
    manager.rebuild_index().cloned()
}

/// Get index, rebuilding if missing or corrupted
pub fn get_or_rebuild_index() -> PresetIndex {
    match load_index() {
        Ok(index) => {
            // Verify index has factory presets
            if index.presets.len() < factory::factory_preset_count() {
                rebuild_index().unwrap_or_else(|_| factory::build_factory_index())
            } else {
                index
            }
        }
        Err(_) => rebuild_index().unwrap_or_else(|_| factory::build_factory_index()),
    }
}

/// List all user preset file names (without extension)
pub fn list_user_preset_files() -> Result<Vec<String>, UserPresetError> {
    let mut manager = UserPresetManager::new()?;
    manager.list_user_presets()
}

/// Load a user preset by file name (without extension)
pub fn load_user_preset(file_name: &str) -> Result<Preset, UserPresetError> {
    let mut manager = UserPresetManager::new()?;
    manager.load_preset(file_name)
}

/// Save a user preset to file
pub fn save_user_preset(preset: &Preset, _file_name: &str) -> Result<(), UserPresetError> {
    let mut manager = UserPresetManager::new()?;
    manager.save_preset(preset, false)?;
    Ok(())
}

/// Overwrite an existing user preset
pub fn overwrite_user_preset(preset: &Preset, _file_name: &str) -> Result<(), UserPresetError> {
    let mut manager = UserPresetManager::new()?;
    manager.save_preset(preset, true)?;
    Ok(())
}

/// Delete a user preset
pub fn delete_user_preset(file_name: &str) -> Result<(), UserPresetError> {
    let mut manager = UserPresetManager::new()?;
    manager.delete_preset(file_name)
}

/// Rename a user preset
pub fn rename_user_preset(old_name: &str, new_name: &str) -> Result<(), UserPresetError> {
    let mut manager = UserPresetManager::new()?;
    manager.rename_preset(old_name, new_name)?;
    Ok(())
}

/// Get a unique filename by appending a number if needed
pub fn get_unique_filename(base: &str) -> Result<String, UserPresetError> {
    let manager = UserPresetManager::new()?;
    manager.get_unique_filename(base)
}

/// Check if a user preset exists
pub fn user_preset_exists(file_name: &str) -> bool {
    UserPresetManager::new()
        .map(|m| m.preset_exists(file_name))
        .unwrap_or(false)
}

/// Get the number of user presets
pub fn user_preset_count() -> usize {
    list_user_preset_files().map(|v| v.len()).unwrap_or(0)
}

/// Create a new user preset from current plugin state (using Patch directly)
pub fn create_user_preset_from_patch(
    patch: &Patch,
    spec: &ElementSpec,
    name: &str,
    author: &str,
) -> Result<Preset, UserPresetError> {
    let mut preset = Preset::new(patch.clone(), spec, false);
    preset.patch.name = name.to_string();
    preset.patch.author = author.to_string();
    Ok(preset)
}

/// Export a user preset to a specific path (for sharing/backup)
pub fn export_user_preset(file_name: &str, destination: &Path) -> Result<(), UserPresetError> {
    let preset = load_user_preset(file_name)?;
    let json = preset.to_json()?;
    fs::write(destination, json)?;
    Ok(())
}

/// Import a user preset from a file
pub fn import_user_preset(
    source: &Path,
    new_name: Option<&str>,
) -> Result<String, UserPresetError> {
    let json = fs::read_to_string(source)?;
    let preset = Preset::from_json(&json)?;

    // Determine filename
    let manager = UserPresetManager::new()?;
    let file_name = if let Some(name) = new_name {
        UserPresetManager::sanitize_file_name(name)?
    } else {
        UserPresetManager::sanitize_file_name(&preset.patch.name)?
    };

    // Ensure unique name
    let final_name = manager.get_unique_filename(&file_name)?;
    save_user_preset(&preset, &final_name)?;

    Ok(final_name)
}

/// Create a user preset from current plugin state
#[allow(clippy::too_many_arguments)]
pub fn create_user_preset_from_state(
    name: String,
    author: String,
    tags: Vec<String>,
    element_atomic_number: u8,
    hydrogen_dual_mode: bool,
    macro_knobs: &crate::core::element_config::MacroKnobs,
    engine_kind: crate::core::engine::EngineKind,
    element_patch: &crate::elements::mapping::ElementPatch,
    midi_learn_bindings: Vec<crate::plugin::parameters::MidiCCBinding>,
) -> Preset {
    let spec = ElementRegistry::get(element_atomic_number)
        .unwrap_or_else(|| ElementRegistry::get(1).unwrap());

    let patch = crate::core::patch::Patch::from_state(
        element_atomic_number,
        hydrogen_dual_mode,
        macro_knobs,
        engine_kind,
        element_patch,
        midi_learn_bindings,
    );

    let mut preset = Preset::new(patch, spec, false);
    preset.patch.name = name;
    preset.patch.author = author;
    preset.patch.version = 1;

    // Add tags to metadata
    if let Some(meta) = &mut preset.metadata {
        meta.tags = tags;
    }

    preset
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::element_config::MacroKnobs;
    use crate::core::engine::EngineKind;
    use crate::core::patch::Patch;
    use crate::elements::registry::ElementRegistry;
    use tempfile::TempDir;

    fn create_test_manager() -> (UserPresetManager, TempDir) {
        let temp_dir = TempDir::new().unwrap();
        // On Windows, use a non-hidden temp directory name to avoid potential issues
        let preset_dir = temp_dir.path().join("presets");
        fs::create_dir_all(&preset_dir).unwrap();
        let manager = UserPresetManager {
            preset_dir,
            index_path: temp_dir.path().join(INDEX_FILE_NAME),
            index: None,
        };
        (manager, temp_dir)
    }

    #[test]
    fn test_sanitize_file_name() {
        assert_eq!(
            UserPresetManager::sanitize_file_name("My Preset").unwrap(),
            "My Preset"
        );
        assert_eq!(
            UserPresetManager::sanitize_file_name("My/Preset").unwrap(),
            "My_Preset"
        );
        assert_eq!(
            UserPresetManager::sanitize_file_name("My\\Preset").unwrap(),
            "My_Preset"
        );
        assert_eq!(
            UserPresetManager::sanitize_file_name("My:Preset").unwrap(),
            "My_Preset"
        );
        assert_eq!(
            UserPresetManager::sanitize_file_name("My*Preset").unwrap(),
            "My_Preset"
        );
        assert_eq!(
            UserPresetManager::sanitize_file_name("  My   Preset  ").unwrap(),
            "My Preset"
        );
        assert_eq!(
            UserPresetManager::sanitize_file_name("CON")
                .unwrap_err()
                .to_string(),
            "Invalid filename: Preset name is reserved"
        );
    }

    #[test]
    fn test_validate_file_name() {
        assert!(UserPresetManager::validate_file_name("MyPreset").is_ok());
        assert!(UserPresetManager::validate_file_name("My-Preset_123").is_ok());

        assert!(UserPresetManager::validate_file_name("").is_err());
        assert!(UserPresetManager::validate_file_name("../evil").is_err());
        assert!(UserPresetManager::validate_file_name("C:\\Windows").is_err());
        assert!(UserPresetManager::validate_file_name("a/b").is_err());
        assert!(UserPresetManager::validate_file_name("a\\b").is_err());
    }

    #[test]
    fn test_ensure_within_sandbox() {
        let temp_dir = TempDir::new().unwrap();
        let sandbox = temp_dir.path();
        let valid_file = sandbox.join("valid.json");
        fs::write(&valid_file, "{}").unwrap();
        assert!(UserPresetManager::ensure_within_sandbox(&valid_file, sandbox).is_ok());

        // Try to escape sandbox
        let outside = temp_dir.path().join("..").join("outside.json");
        assert!(UserPresetManager::ensure_within_sandbox(&outside, sandbox).is_err());
    }

    #[test]
    fn test_save_load_delete_preset() {
        let (mut manager, _temp_dir) = create_test_manager();

        // Create a preset
        let spec = ElementRegistry::get(26).unwrap(); // Iron
        let patch = Patch::new(26, EngineKind::Subtractive);
        let mut preset = Preset::new(patch, spec, false);
        preset.patch.name = "My Iron Lead".to_string();
        preset.patch.author = "Test User".to_string();

        // Save
        let file_name = manager.save_preset(&preset, false).unwrap();
        assert!(!file_name.is_empty());

        // Load
        let loaded = manager.load_preset(&file_name).unwrap();
        assert_eq!(loaded.patch.name, "My Iron Lead");
        assert_eq!(loaded.patch.author, "Test User");
        assert_eq!(loaded.patch.element_atomic_number, 26);

        // List
        let list = manager.list_user_presets().unwrap();
        assert_eq!(list.len(), 1);
        assert_eq!(list[0], file_name);

        // Delete
        manager.delete_preset(&file_name).unwrap();
        let list = manager.list_user_presets().unwrap();
        assert_eq!(list.len(), 0);
    }

    #[test]
    fn test_overwrite_preset() {
        let (mut manager, _temp_dir) = create_test_manager();

        let spec = ElementRegistry::get(26).unwrap();
        let patch = Patch::new(26, EngineKind::Subtractive);
        let mut preset = Preset::new(patch, spec, false);
        preset.patch.name = "Test Preset".to_string();

        // Save first time
        let file_name = manager.save_preset(&preset, false).unwrap();

        // Try to save again without overwrite - should fail
        assert!(manager.save_preset(&preset, false).is_err());

        // Save with overwrite - should succeed (same name, different content)
        preset.patch.author = "Updated Author".to_string();
        let file_name2 = manager.save_preset(&preset, true).unwrap();
        assert_eq!(file_name, file_name2);

        let loaded = manager.load_preset(&file_name).unwrap();
        assert_eq!(loaded.patch.author, "Updated Author");
    }

    #[test]
    fn test_rename_preset() {
        let (mut manager, _temp_dir) = create_test_manager();

        let spec = ElementRegistry::get(26).unwrap();
        let mut patch = Patch::new(26, EngineKind::Subtractive);
        patch.name = "Original".to_string();
        let preset = Preset::new(patch, spec, false);

        let file_name = manager.save_preset(&preset, false).unwrap();
        eprintln!("Saved file_name: '{}'", file_name);
        eprintln!("Preset dir: {:?}", manager.preset_dir);
        let file_path = manager.preset_dir.join(format!("{}.json", file_name));
        eprintln!("File path exists: {}", file_path.exists());

        // Rename
        let new_file_name = manager.rename_preset(&file_name, "Renamed").unwrap();
        assert_ne!(file_name, new_file_name);

        // Old name should not exist
        assert!(manager.load_preset(&file_name).is_err());

        // New name should exist
        let loaded = manager.load_preset(&new_file_name).unwrap();
        assert_eq!(loaded.patch.name, "Renamed");
    }

    #[test]
    fn test_duplicate_preset() {
        let (mut manager, _temp_dir) = create_test_manager();

        let spec = ElementRegistry::get(26).unwrap();
        let patch = Patch::new(26, EngineKind::Subtractive);
        let mut preset = Preset::new(patch, spec, false);
        preset.patch.name = "Original".to_string();

        let file_name = manager.save_preset(&preset, false).unwrap();

        // Duplicate
        let new_file_name = manager.duplicate_preset(&file_name, "Copy").unwrap();
        assert_ne!(file_name, new_file_name);

        // Both should exist
        let list = manager.list_user_presets().unwrap();
        assert_eq!(list.len(), 2);

        let original = manager.load_preset(&file_name).unwrap();
        let copy = manager.load_preset(&new_file_name).unwrap();
        assert_eq!(original.patch.name, "Original");
        assert_eq!(copy.patch.name, "Copy");
    }

    #[test]
    fn test_index_persistence() {
        let temp_dir = TempDir::new().unwrap();
        let mut manager = UserPresetManager {
            preset_dir: temp_dir.path().to_path_buf(),
            index_path: temp_dir.path().join(INDEX_FILE_NAME),
            index: None,
        };

        let spec = ElementRegistry::get(26).unwrap();
        let mut patch = Patch::new(26, EngineKind::Subtractive);
        patch.name = "Persist Test".to_string();
        let preset = Preset::new(patch, spec, false);

        manager.save_preset(&preset, false).unwrap();

        // Create new manager instance (simulates restart) pointing to same directory
        let mut manager2 = UserPresetManager {
            preset_dir: manager.preset_dir.clone(),
            index_path: manager.index_path.clone(),
            index: None,
        };

        // Index should be loaded from file
        let index = manager2.load_index().unwrap();
        let user_entries = index.filter_by_factory(false);
        assert_eq!(user_entries.len(), 1);
        assert_eq!(user_entries[0].metadata.name, "Persist Test");

        // Keep temp_dir alive until end of test
        drop(temp_dir);
    }

    #[test]
    fn test_corrupt_preset_file() {
        let (mut manager, _temp_dir) = create_test_manager();

        // Write corrupt JSON
        let corrupt_path = manager.preset_dir.join("corrupt.json");
        fs::write(&corrupt_path, "{ not valid json }").unwrap();

        // Rebuild index should skip corrupt file
        let index = manager.rebuild_index().unwrap();
        let user_entries = index.filter_by_factory(false);
        // Factory presets still there
        let factory_entries = index.filter_by_factory(true);
        assert_eq!(factory_entries.len(), 94);
        // Corrupt file should not be indexed
        assert_eq!(user_entries.len(), 0);
    }

    #[test]
    fn test_oversized_preset_file() {
        let (mut manager, _temp_dir) = create_test_manager();

        // Write oversized file (> 10 MB)
        let large_path = manager.preset_dir.join("large.json");
        let large_data = "x".repeat((MAX_PRESET_FILE_SIZE + 100) as usize);
        fs::write(&large_path, large_data).unwrap();

        // Rebuild index should skip oversized file
        let index = manager.rebuild_index().unwrap();
        let user_entries = index.filter_by_factory(false);
        assert_eq!(user_entries.len(), 0);
    }

    #[test]
    fn test_path_traversal_rejected() {
        let (mut manager, _temp_dir) = create_test_manager();

        let spec = ElementRegistry::get(26).unwrap();
        let patch = Patch::new(26, EngineKind::Subtractive);
        let mut preset = Preset::new(patch, spec, false);
        preset.patch.name = "Test".to_string();

        // Try to save with path traversal in name (sanitized)
        let file_name = manager.save_preset(&preset, false).unwrap();
        // Should be sanitized to safe name
        assert!(!file_name.contains(".."));
        assert!(!file_name.contains("/"));
        assert!(!file_name.contains("\\"));

        // Direct load with traversal should fail
        assert!(manager.load_preset("../evil").is_err());
        assert!(manager.load_preset("C:\\Windows\\evil").is_err());
        assert!(manager.load_preset("a/b").is_err());
    }

    #[test]
    fn test_create_user_preset_from_state() {
        let spec = ElementRegistry::get(79).unwrap(); // Gold
        let macro_knobs = MacroKnobs::new(0.3, 0.7, 0.2, 0.8);
        let element_patch = crate::elements::factory::create_patch(spec, macro_knobs);

        let preset = create_user_preset_from_state(
            "Gold Pad".to_string(),
            "Me".to_string(),
            vec!["pad".to_string(), "ambient".to_string()],
            79,
            false,
            &macro_knobs,
            EngineKind::Subtractive,
            &element_patch,
            Vec::new(),
        );

        assert_eq!(preset.patch.name, "Gold Pad");
        assert_eq!(preset.patch.element_atomic_number, 79);
        assert!(!preset.patch.hydrogen_dual_mode);
        assert_eq!(preset.patch.macro_knobs.mass, 0.3);
        assert_eq!(preset.patch.macro_knobs.reactivity, 0.7);
        assert_eq!(preset.patch.macro_knobs.state, 0.2);
        assert_eq!(preset.patch.macro_knobs.radiance, 0.8);
        assert_eq!(
            preset.patch.get_engine_kind(),
            Some(EngineKind::Subtractive)
        );
    }
}
