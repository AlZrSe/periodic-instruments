//! Preset browser — UI integration for preset browsing and loading
//!
//! This module provides the data structures and callbacks needed by the
//! VSTGUI editor to display and interact with the preset browser.

use crate::core::patch::Patch;
use crate::plugin::processor::ParamEvent;
use crate::presets::factory;
use crate::presets::model::{GroupCategory, Preset, PresetIndex, PresetIndexEntry};
use crate::presets::user::UserPresetManager;
use crossbeam_channel::Sender;
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

// ============================================================================
// Legacy API for iced UI compatibility
// ============================================================================

/// Sort modes for preset listing (legacy API)
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum SortMode {
    #[default]
    /// By element atomic number
    ByElement,
    /// By preset name (alphabetical)
    ByName,
    /// By category, then element
    ByCategory,
    /// By modification time (newest first)
    ByModified,
    /// By author
    ByAuthor,
}

/// Legacy filter state for UI (includes search and sort)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct LegacyBrowserFilter {
    /// Search query (case-insensitive)
    pub search_query: String,
    /// Filter by group (1–18)
    pub group: Option<u8>,
    /// Filter by period (1–7)
    pub period: Option<u8>,
    /// Filter by block (s, p, d, f)
    pub block: Option<char>,
    /// Filter by category
    pub category: Option<GroupCategory>,
    /// Filter by factory vs user presets
    pub is_factory: Option<bool>,
    /// Sort mode
    pub sort_mode: SortMode,
}

impl LegacyBrowserFilter {
    /// Create a new empty filter
    pub fn new() -> Self {
        Self::default()
    }

    /// Check if any filter is active
    pub fn is_active(&self) -> bool {
        !self.search_query.is_empty()
            || self.group.is_some()
            || self.period.is_some()
            || self.block.is_some()
            || self.category.is_some()
            || self.is_factory.is_some()
    }

    /// Clear all filters
    pub fn clear(&mut self) {
        *self = Self::default()
    }

    /// Set search query
    pub fn set_search(&mut self, query: String) {
        self.search_query = query
    }

    /// Set group filter
    pub fn set_group(&mut self, group: Option<u8>) {
        self.group = group
    }

    /// Set period filter
    pub fn set_period(&mut self, period: Option<u8>) {
        self.period = period
    }

    /// Set block filter
    pub fn set_block(&mut self, block: Option<char>) {
        self.block = block
    }

    /// Set category filter
    pub fn set_category(&mut self, category: Option<GroupCategory>) {
        self.category = category
    }

    /// Set factory/user filter
    pub fn set_factory(&mut self, is_factory: Option<bool>) {
        self.is_factory = is_factory
    }

    /// Set sort mode
    pub fn set_sort(&mut self, mode: SortMode) {
        self.sort_mode = mode
    }
}

/// Messages for browser UI interaction (legacy API)
#[derive(Debug, Clone)]
pub enum BrowserMessage {
    /// Set search query
    SearchChanged(String),
    /// Set group filter
    GroupFilterChanged(Option<u8>),
    /// Set period filter
    PeriodFilterChanged(Option<u8>),
    /// Set block filter
    BlockFilterChanged(Option<char>),
    /// Set category filter
    CategoryFilterChanged(Option<GroupCategory>),
    /// Set factory/user filter
    FactoryFilterChanged(Option<bool>),
    /// Set sort mode
    SortModeChanged(SortMode),
    /// Select preset by file name
    SelectPreset(String),
    /// Select preset by index in filtered list
    SelectPresetByIndex(usize),
    /// Clear selection
    ClearSelection,
    /// Load preview for selected preset
    LoadPreview,
    /// Refresh index from disk
    RefreshIndex,
    /// Rebuild index from scratch
    RebuildIndex,
    /// Create new user preset
    CreatePreset { name: String, author: String },
    /// Save (overwrite) user preset
    SavePreset(String),
    /// Delete user preset
    DeletePreset(String),
    /// Rename user preset
    RenamePreset { old_name: String, new_name: String },
    /// Export preset
    ExportPreset {
        file_name: String,
        path: std::path::PathBuf,
    },
    /// Import preset
    ImportPreset {
        path: std::path::PathBuf,
        new_name: Option<String>,
    },
    /// Clear all filters
    ClearFilters,
}

// ============================================================================
// Modern audio-thread-integrated browser (new API)
// ============================================================================

/// Filter state for the preset browser (new API - no search/sort in filter)
#[derive(Debug, Clone, Default, PartialEq)]
pub struct BrowserFilter {
    /// Filter by group (1–18), None = all
    pub group: Option<u8>,
    /// Filter by period (1–7), None = all
    pub period: Option<u8>,
    /// Filter by block ('s', 'p', 'd', 'f'), None = all
    pub block: Option<char>,
    /// Filter by category, None = all
    pub category: Option<GroupCategory>,
    /// Filter by factory/user, None = all
    pub is_factory: Option<bool>,
}

impl BrowserFilter {
    /// Create a new empty filter
    pub fn new() -> Self {
        Self::default()
    }

    /// Check if any filter is active
    pub fn is_active(&self) -> bool {
        self.group.is_some()
            || self.period.is_some()
            || self.block.is_some()
            || self.category.is_some()
            || self.is_factory.is_some()
    }

    /// Clear all filters
    pub fn clear(&mut self) {
        *self = Self::default()
    }
}

/// Preset browser state for UI (new API)
pub struct PresetBrowser {
    /// User preset manager
    user_manager: Arc<Mutex<UserPresetManager>>,
    /// Cached preset index (combined factory + user)
    index: Arc<Mutex<PresetIndex>>,
    /// Current filter
    filter: BrowserFilter,
    /// Search query (separate from filter)
    search_query: String,
    /// Filtered preset entries (updated when filter/search changes)
    filtered_entries: Vec<PresetIndexEntry>,
    /// Selected entry index in filtered_entries
    selected_index: Option<usize>,
    /// Parameter event sender (for loading presets)
    param_sender: Sender<ParamEvent>,
    /// Callback when a preset is loaded (for UI updates)
    on_preset_loaded: Option<Box<dyn Fn(&Preset) + Send + Sync>>,
}

impl PresetBrowser {
    /// Create a new preset browser (new API)
    pub fn new(param_sender: Sender<ParamEvent>) -> Result<Self, Box<dyn std::error::Error>> {
        let user_manager = Arc::new(Mutex::new(UserPresetManager::new()?));
        let index = Arc::new(Mutex::new(factory::build_factory_index()));

        // Merge user presets into index
        {
            let mut user_mgr = user_manager.lock().unwrap();
            let user_index = user_mgr.load_index()?;
            let mut idx = index.lock().unwrap();
            for entry in user_index.all_entries() {
                if !entry.metadata.is_factory {
                    idx.upsert(entry.clone());
                }
            }
        }

        Ok(Self {
            user_manager,
            index,
            filter: BrowserFilter::default(),
            search_query: String::new(),
            filtered_entries: Vec::new(),
            selected_index: None,
            param_sender,
            on_preset_loaded: None,
        })
    }

    /// Set callback for when a preset is loaded
    pub fn set_on_preset_loaded<F>(&mut self, callback: F)
    where
        F: Fn(&Preset) + Send + Sync + 'static,
    {
        self.on_preset_loaded = Some(Box::new(callback));
    }

    /// Refresh the index (call after save/delete/rename)
    pub fn refresh(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let user_index = {
            let mut user_mgr = self.user_manager.lock().unwrap();
            user_mgr.rebuild_index()?.clone()
        };

        {
            let mut idx = self.index.lock().unwrap();
            // Start with factory presets
            *idx = factory::build_factory_index();
            // Merge user presets
            for entry in user_index.all_entries() {
                if !entry.metadata.is_factory {
                    idx.upsert(entry.clone());
                }
            }
        } // Drop idx lock here

        self.apply_filter();
        Ok(())
    }

    /// Get the current filter
    pub fn filter(&self) -> &BrowserFilter {
        &self.filter
    }

    /// Get mutable filter reference
    pub fn filter_mut(&mut self) -> &mut BrowserFilter {
        &mut self.filter
    }

    /// Set filter and apply
    pub fn set_filter(&mut self, filter: BrowserFilter) {
        self.filter = filter;
        self.apply_filter();
    }

    /// Set search query
    pub fn set_search_query(&mut self, query: String) {
        self.search_query = query;
        self.apply_filter();
    }

    /// Set group filter
    pub fn set_group_filter(&mut self, group: Option<u8>) {
        self.filter.group = group;
        self.apply_filter();
    }

    /// Set period filter
    pub fn set_period_filter(&mut self, period: Option<u8>) {
        self.filter.period = period;
        self.apply_filter();
    }

    /// Set block filter
    pub fn set_block_filter(&mut self, block: Option<char>) {
        self.filter.block = block;
        self.apply_filter();
    }

    /// Set category filter
    pub fn set_category_filter(&mut self, category: Option<GroupCategory>) {
        self.filter.category = category;
        self.apply_filter();
    }

    /// Set factory/user filter
    pub fn set_factory_filter(&mut self, is_factory: Option<bool>) {
        self.filter.is_factory = is_factory;
        self.apply_filter();
    }

    /// Clear all filters
    pub fn clear_filters(&mut self) {
        self.filter.clear();
        self.search_query.clear();
        self.apply_filter();
    }

    /// Apply current filter and search to index
    fn apply_filter(&mut self) {
        let index = self.index.lock().unwrap();
        let results = index.filter(
            self.filter.group,
            self.filter.period,
            self.filter.block,
            self.filter.category,
            self.filter.is_factory,
            if self.search_query.is_empty() {
                None
            } else {
                Some(&self.search_query)
            },
        );
        self.filtered_entries = results.into_iter().cloned().collect();
        self.selected_index = if self.filtered_entries.is_empty() {
            None
        } else {
            Some(0)
        };
    }

    /// Get filtered entries for display
    pub fn filtered_entries(&self) -> &[PresetIndexEntry] {
        &self.filtered_entries
    }

    /// Get filtered entries as references (legacy compatibility)
    pub fn filtered_entry_refs(&self) -> Vec<&PresetIndexEntry> {
        self.filtered_entries.iter().collect()
    }

    /// Get selected entry
    pub fn selected_entry(&self) -> Option<&PresetIndexEntry> {
        self.selected_index
            .and_then(|i| self.filtered_entries.get(i))
    }

    /// Get currently selected preset file name (legacy compatibility)
    pub fn selected(&self) -> Option<&str> {
        self.selected_entry().map(|e| e.file_name.as_str())
    }

    /// Set selected index
    pub fn set_selected_index(&mut self, index: Option<usize>) {
        if let Some(i) = index {
            if i < self.filtered_entries.len() {
                self.selected_index = Some(i);
            }
        } else {
            self.selected_index = None;
        }
    }

    /// Select by file name (legacy compatibility)
    pub fn select(&mut self, file_name: Option<&str>) {
        if let Some(name) = file_name {
            if let Some(pos) = self
                .filtered_entries
                .iter()
                .position(|e| e.file_name == name)
            {
                self.selected_index = Some(pos);
            }
        } else {
            self.selected_index = None;
        }
    }

    /// Select by index in filtered list (legacy compatibility)
    pub fn select_by_index(&mut self, index: usize) -> bool {
        if index < self.filtered_entries.len() {
            self.selected_index = Some(index);
            true
        } else {
            false
        }
    }

    /// Select next entry
    pub fn select_next(&mut self) {
        if let Some(i) = self.selected_index {
            if i + 1 < self.filtered_entries.len() {
                self.selected_index = Some(i + 1);
            }
        } else if !self.filtered_entries.is_empty() {
            self.selected_index = Some(0);
        }
    }

    /// Select previous entry
    pub fn select_prev(&mut self) {
        if let Some(i) = self.selected_index {
            if i > 0 {
                self.selected_index = Some(i - 1);
            }
        } else if !self.filtered_entries.is_empty() {
            self.selected_index = Some(self.filtered_entries.len() - 1);
        }
    }

    /// Load the selected preset (new API - uses ParamEvent::LoadPreset)
    pub fn load_selected(&mut self) -> Result<(), Box<dyn std::error::Error>> {
        let entry = match self.selected_entry() {
            Some(e) => e.clone(),
            None => return Err("No preset selected".into()),
        };

        let preset = if entry.metadata.is_factory {
            // Factory preset - generate on demand
            factory::get_factory_preset(entry.metadata.element_atomic_number)
                .ok_or("Factory preset not found")?
        } else {
            // User preset - load from disk
            let mut user_mgr = self.user_manager.lock().unwrap();
            user_mgr.load_preset(&entry.file_name)?
        };

        // Send full preset to audio thread via ParamEvent::LoadPreset
        self.param_sender
            .send(ParamEvent::LoadPreset(Box::new(preset.patch.clone())))?;

        // Notify UI callback
        if let Some(cb) = &self.on_preset_loaded {
            cb(&preset);
        }

        Ok(())
    }

    /// Load a preset by file name (legacy compatibility - loads full preset for preview)
    pub fn load_preset(&self, file_name: &str) -> Result<Preset, Box<dyn std::error::Error>> {
        // Check if factory preset
        if file_name.starts_with("factory_") {
            if let Some(z) = file_name
                .strip_prefix("factory_")
                .and_then(|s| s.strip_suffix(".json"))
            {
                if let Ok(atomic_number) = z.parse::<u8>() {
                    return Ok(factory::get_factory_preset(atomic_number).unwrap());
                }
            }
        }

        // User preset
        let mut user_mgr = self.user_manager.lock().unwrap();
        user_mgr.load_preset(file_name).map_err(Into::into)
    }

    /// Load the selected preset for preview (legacy compatibility)
    pub fn load_preview(&mut self) -> Result<&Preset, Box<dyn std::error::Error>> {
        // For now, just load the selected preset
        // The preview is not cached in new API
        let entry = match self.selected_entry() {
            Some(e) => e.clone(),
            None => return Err("No preset selected".into()),
        };

        let preset = if entry.metadata.is_factory {
            factory::get_factory_preset(entry.metadata.element_atomic_number)
                .ok_or("Factory preset not found")?
        } else {
            let mut user_mgr = self.user_manager.lock().unwrap();
            user_mgr.load_preset(&entry.file_name)?
        };

        Ok(Box::leak(Box::new(preset))) // Note: This leaks memory - for legacy compat only
    }

    /// Clear preview (legacy compatibility - no-op in new API)
    pub fn clear_preview(&mut self) {
        // No-op in new API
    }

    /// Get preview preset (legacy compatibility - returns None in new API)
    pub fn preview_preset(&self) -> Option<&Preset> {
        None
    }

    /// Save current state as a user preset (new API)
    pub fn save_user_preset(
        &mut self,
        name: String,
        author: String,
        tags: Vec<String>,
        preset: Preset,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let mut preset = preset;
        preset.patch.name = name;
        preset.patch.author = author;
        if let Some(meta) = &mut preset.metadata {
            meta.tags = tags;
        }

        let file_name = {
            let mut user_mgr = self.user_manager.lock().unwrap();
            user_mgr.save_preset(&preset, false)?
        };

        // Refresh index (after dropping user_mgr lock)
        self.refresh()?;

        Ok(file_name)
    }

    /// Save user preset from preview (legacy compatibility)
    pub fn save_user_preset_legacy(
        &mut self,
        file_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // This would need the current patch from the plugin
        // For legacy compatibility, return an error indicating plugin context needed
        Err("save_user_preset requires plugin context (current patch)".into())
    }

    /// Delete a user preset
    pub fn delete_user_preset(
        &mut self,
        file_name: &str,
    ) -> Result<(), Box<dyn std::error::Error>> {
        {
            let mut user_mgr = self.user_manager.lock().unwrap();
            user_mgr.delete_preset(file_name)?;
        }
        // Refresh index (after dropping user_mgr lock)
        self.refresh()?;
        Ok(())
    }

    /// Rename a user preset
    pub fn rename_user_preset(
        &mut self,
        old_file_name: &str,
        new_name: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let new_file_name = {
            let mut user_mgr = self.user_manager.lock().unwrap();
            user_mgr.rename_preset(old_file_name, new_name)?
        };
        // Refresh index (after dropping user_mgr lock)
        self.refresh()?;
        Ok(new_file_name)
    }

    /// Duplicate a user preset
    pub fn duplicate_user_preset(
        &mut self,
        file_name: &str,
        new_name: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let new_file_name = {
            let mut user_mgr = self.user_manager.lock().unwrap();
            user_mgr.duplicate_preset(file_name, new_name)?
        };
        // Refresh index (after dropping user_mgr lock)
        self.refresh()?;
        Ok(new_file_name)
    }

    /// Get total preset count (factory + user)
    pub fn total_count(&self) -> usize {
        self.index.lock().unwrap().presets.len()
    }

    /// Get factory preset count
    pub fn factory_count(&self) -> usize {
        self.index.lock().unwrap().filter_by_factory(true).len()
    }

    /// Get user preset count
    pub fn user_count(&self) -> usize {
        self.index.lock().unwrap().filter_by_factory(false).len()
    }

    /// Get filtered count
    pub fn filtered_count(&self) -> usize {
        self.filtered_entries.len()
    }

    /// Get available groups (1–18) that have presets
    pub fn available_groups(&self) -> Vec<u8> {
        let index = self.index.lock().unwrap();
        let mut groups: Vec<u8> = index.presets.values().map(|e| e.metadata.group).collect();
        groups.sort();
        groups.dedup();
        groups
    }

    /// Get available periods (1–7) that have presets
    pub fn available_periods(&self) -> Vec<u8> {
        let index = self.index.lock().unwrap();
        let mut periods: Vec<u8> = index.presets.values().map(|e| e.metadata.period).collect();
        periods.sort();
        periods.dedup();
        periods
    }

    /// Get available blocks that have presets
    pub fn available_blocks(&self) -> Vec<char> {
        let index = self.index.lock().unwrap();
        let mut blocks: Vec<char> = index.presets.values().map(|e| e.metadata.block).collect();
        blocks.sort();
        blocks.dedup();
        blocks
    }

    /// Get available categories that have presets
    pub fn available_categories(&self) -> Vec<GroupCategory> {
        let index = self.index.lock().unwrap();
        let mut categories: Vec<GroupCategory> = index
            .presets
            .values()
            .map(|e| e.metadata.category)
            .collect();
        categories.sort_by_key(|c| *c as u8);
        categories.dedup();
        categories
    }

    /// Get category display name (legacy compatibility)
    pub fn category_name(&self, category: GroupCategory) -> &'static str {
        match category {
            GroupCategory::AlkaliMetal => "Alkali Metals",
            GroupCategory::AlkalineEarthMetal => "Alkaline Earth Metals",
            GroupCategory::TransitionMetal => "Transition Metals",
            GroupCategory::PostTransitionMetal => "Post-Transition Metals",
            GroupCategory::Metalloid => "Metalloids",
            GroupCategory::Nonmetal => "Nonmetals",
            GroupCategory::Halogen => "Halogens",
            GroupCategory::NobleGas => "Noble Gases",
            GroupCategory::Lanthanide => "Lanthanides",
            GroupCategory::Actinide => "Actinides",
        }
    }

    /// Get all category names for UI dropdown (legacy compatibility)
    pub fn all_category_names(&self) -> Vec<(GroupCategory, &'static str)> {
        vec![
            (GroupCategory::AlkaliMetal, "Alkali Metals"),
            (GroupCategory::AlkalineEarthMetal, "Alkaline Earth Metals"),
            (GroupCategory::TransitionMetal, "Transition Metals"),
            (GroupCategory::PostTransitionMetal, "Post-Transition Metals"),
            (GroupCategory::Metalloid, "Metalloids"),
            (GroupCategory::Nonmetal, "Nonmetals"),
            (GroupCategory::Halogen, "Halogens"),
            (GroupCategory::NobleGas, "Noble Gases"),
            (GroupCategory::Lanthanide, "Lanthanides"),
            (GroupCategory::Actinide, "Actinides"),
        ]
    }

    /// Check if a file name is a factory preset (legacy compatibility)
    pub fn is_factory_preset(file_name: &str) -> bool {
        file_name.starts_with("factory_")
    }

    /// Check if a file name is a user preset (legacy compatibility)
    pub fn is_user_preset(file_name: &str) -> bool {
        !Self::is_factory_preset(file_name)
    }

    /// Get factory preset for element (by atomic number) (legacy compatibility)
    pub fn get_factory_preset(atomic_number: u8) -> Option<Preset> {
        factory::get_factory_preset(atomic_number)
    }

    /// Get all factory presets (legacy compatibility)
    pub fn all_factory_presets() -> Vec<Preset> {
        factory::all_factory_presets()
    }

    /// Create a new user preset from current plugin state (legacy compatibility)
    pub fn create_user_preset(
        &mut self,
        patch: &Patch,
        spec: &crate::elements::spec::ElementSpec,
        name: &str,
        author: &str,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let preset =
            crate::presets::user::create_user_preset_from_patch(patch, spec, name, author)?;
        let file_name = crate::presets::user::get_unique_filename(name)?;
        crate::presets::user::save_user_preset(&preset, &file_name)?;
        self.refresh()?;
        Ok(file_name)
    }

    /// Export a user preset to a file (legacy compatibility)
    pub fn export_preset(
        &self,
        file_name: &str,
        destination: &std::path::Path,
    ) -> Result<(), Box<dyn std::error::Error>> {
        crate::presets::user::export_user_preset(file_name, destination).map_err(Into::into)
    }

    /// Import a user preset from a file (legacy compatibility)
    pub fn import_preset(
        &mut self,
        source: &std::path::Path,
        new_name: Option<&str>,
    ) -> Result<String, Box<dyn std::error::Error>> {
        let name = crate::presets::user::import_user_preset(source, new_name)?;
        self.refresh()?;
        Ok(name)
    }
}

// C-compatible interface for VSTGUI editor
pub mod ffi {
    use super::*;
    use std::os::raw::c_char;

    /// Opaque handle for PresetBrowser
    pub struct PresetBrowserHandle(pub Arc<Mutex<PresetBrowser>>);

    /// Create a new preset browser
    #[no_mangle]
    pub extern "C" fn preset_browser_create(
        param_sender_ptr: *mut std::ffi::c_void,
    ) -> *mut PresetBrowserHandle {
        // In real implementation, we'd need to properly pass the sender
        // For now, this is a placeholder
        std::ptr::null_mut()
    }

    /// Destroy a preset browser
    #[no_mangle]
    pub extern "C" fn preset_browser_destroy(handle: *mut PresetBrowserHandle) {
        if !handle.is_null() {
            unsafe { drop(Box::from_raw(handle)) };
        }
    }

    /// Get filtered entry count
    #[no_mangle]
    pub extern "C" fn preset_browser_get_filtered_count(handle: *mut PresetBrowserHandle) -> usize {
        if handle.is_null() {
            return 0;
        }
        let browser = unsafe { &(*handle).0 };
        let browser = browser.lock().unwrap();
        browser.filtered_count()
    }

    /// Get entry name at index
    #[no_mangle]
    pub extern "C" fn preset_browser_get_entry_name(
        handle: *mut PresetBrowserHandle,
        index: usize,
        buffer: *mut c_char,
        buffer_size: usize,
    ) {
        if handle.is_null() || buffer.is_null() || buffer_size == 0 {
            return;
        }
        let browser = unsafe { &(*handle).0 };
        let browser = browser.lock().unwrap();
        if let Some(entry) = browser.filtered_entries().get(index) {
            let name = entry.metadata.name.as_bytes();
            let len = name.len().min(buffer_size - 1);
            unsafe {
                std::ptr::copy_nonoverlapping(name.as_ptr(), buffer as *mut u8, len);
                *buffer.add(len) = 0;
            }
        }
    }

    /// Get entry element symbol at index
    #[no_mangle]
    pub extern "C" fn preset_browser_get_entry_symbol(
        handle: *mut PresetBrowserHandle,
        index: usize,
        buffer: *mut c_char,
        buffer_size: usize,
    ) {
        if handle.is_null() || buffer.is_null() || buffer_size == 0 {
            return;
        }
        let browser = unsafe { &(*handle).0 };
        let browser = browser.lock().unwrap();
        if let Some(entry) = browser.filtered_entries().get(index) {
            let symbol = entry.metadata.element_symbol.as_bytes();
            let len = symbol.len().min(buffer_size - 1);
            unsafe {
                std::ptr::copy_nonoverlapping(symbol.as_ptr(), buffer as *mut u8, len);
                *buffer.add(len) = 0;
            }
        }
    }

    /// Get entry atomic number at index
    #[no_mangle]
    pub extern "C" fn preset_browser_get_entry_atomic_number(
        handle: *mut PresetBrowserHandle,
        index: usize,
    ) -> u8 {
        if handle.is_null() {
            return 0;
        }
        let browser = unsafe { &(*handle).0 };
        let browser = browser.lock().unwrap();
        browser
            .filtered_entries()
            .get(index)
            .map(|e| e.metadata.element_atomic_number)
            .unwrap_or(0)
    }

    /// Get entry is_factory at index
    #[no_mangle]
    pub extern "C" fn preset_browser_get_entry_is_factory(
        handle: *mut PresetBrowserHandle,
        index: usize,
    ) -> bool {
        if handle.is_null() {
            return false;
        }
        let browser = unsafe { &(*handle).0 };
        let browser = browser.lock().unwrap();
        browser
            .filtered_entries()
            .get(index)
            .map(|e| e.metadata.is_factory)
            .unwrap_or(false)
    }

    /// Load selected preset
    #[no_mangle]
    pub extern "C" fn preset_browser_load_selected(handle: *mut PresetBrowserHandle) -> bool {
        if handle.is_null() {
            return false;
        }
        let browser = unsafe { &(*handle).0 };
        let mut browser = browser.lock().unwrap();
        browser.load_selected().is_ok()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::element_config::MacroKnobs;
    use crate::core::engine::EngineKind;
    use crate::core::patch::Patch;
    use crate::elements::registry::ElementRegistry;
    use crossbeam_channel::bounded;

    fn create_test_browser() -> PresetBrowser {
        let (sender, _receiver) = bounded(32);
        PresetBrowser::new(sender).unwrap()
    }

    #[test]
    fn test_browser_creation() {
        let browser = create_test_browser();
        assert_eq!(browser.factory_count(), 94);
        assert_eq!(browser.user_count(), 0);
        assert_eq!(browser.total_count(), 94);
    }

    #[test]
    fn test_browser_filter_by_group() {
        let mut browser = create_test_browser();
        browser.set_group_filter(Some(8)); // Group 8 (Fe, Ru, Os, Hs)
        assert!(browser.filtered_count() > 0);
        for entry in browser.filtered_entries() {
            assert_eq!(entry.metadata.group, 8);
        }
    }

    #[test]
    fn test_browser_filter_by_period() {
        let mut browser = create_test_browser();
        browser.set_period_filter(Some(4)); // Period 4
        assert!(browser.filtered_count() > 0);
        for entry in browser.filtered_entries() {
            assert_eq!(entry.metadata.period, 4);
        }
    }

    #[test]
    fn test_browser_filter_by_block() {
        let mut browser = create_test_browser();
        browser.set_block_filter(Some('d')); // d-block
        assert!(browser.filtered_count() > 0);
        for entry in browser.filtered_entries() {
            assert_eq!(entry.metadata.block, 'd');
        }
    }

    #[test]
    fn test_browser_filter_by_category() {
        let mut browser = create_test_browser();
        browser.set_category_filter(Some(GroupCategory::TransitionMetal));
        assert!(browser.filtered_count() > 0);
        for entry in browser.filtered_entries() {
            assert_eq!(entry.metadata.category, GroupCategory::TransitionMetal);
        }
    }

    #[test]
    fn test_browser_search() {
        let mut browser = create_test_browser();
        browser.set_search_query("Iron".to_string());
        assert_eq!(browser.filtered_count(), 1);
        assert_eq!(browser.filtered_entries()[0].metadata.element_symbol, "Fe");

        // "Au" matches author "Periodic Instruments" (contains "au" in "instruments")
        // Search for "Gold" to match element name instead
        browser.set_search_query("Gold".to_string());
        assert_eq!(browser.filtered_count(), 1);
        assert_eq!(browser.filtered_entries()[0].metadata.element_symbol, "Au");

        browser.set_search_query("Default".to_string());
        assert_eq!(browser.filtered_count(), 94); // All factory presets have "Default" in name
    }

    #[test]
    fn test_browser_combined_filters() {
        let mut browser = create_test_browser();
        browser.set_filter(BrowserFilter {
            group: Some(8),
            period: Some(4),
            block: Some('d'),
            category: Some(GroupCategory::TransitionMetal),
            is_factory: Some(true),
        });
        assert_eq!(browser.filtered_count(), 1);
        assert_eq!(browser.filtered_entries()[0].metadata.element_symbol, "Fe");
    }

    #[test]
    fn test_browser_keyboard_navigation() {
        let mut browser = create_test_browser();
        browser.set_search_query("Carbon".to_string());
        assert_eq!(browser.filtered_count(), 1);

        // Add another match
        browser.clear_filters();
        browser.set_search_query("Default".to_string());
        assert_eq!(browser.filtered_count(), 94);

        // Test navigation
        assert_eq!(browser.selected_index, Some(0));
        browser.select_next();
        assert_eq!(browser.selected_index, Some(1));
        browser.select_prev();
        assert_eq!(browser.selected_index, Some(0));
        browser.select_prev(); // Should wrap or stay at 0
        assert_eq!(browser.selected_index, Some(0));
    }

    #[test]
    fn test_browser_available_filters() {
        let browser = create_test_browser();

        let groups = browser.available_groups();
        assert_eq!(groups.len(), 18); // All 18 groups represented
        assert!(groups.contains(&1));
        assert!(groups.contains(&18));

        let periods = browser.available_periods();
        assert_eq!(periods.len(), 7); // All 7 periods
        assert!(periods.contains(&1));
        assert!(periods.contains(&7));

        let blocks = browser.available_blocks();
        assert_eq!(blocks.len(), 4); // s, p, d, f
        assert!(blocks.contains(&'s'));
        assert!(blocks.contains(&'p'));
        assert!(blocks.contains(&'d'));
        assert!(blocks.contains(&'f'));

        let categories = browser.available_categories();
        assert_eq!(categories.len(), 10); // All 10 categories
    }

    #[test]
    fn test_browser_load_factory_preset() {
        let (sender, receiver) = bounded(32);
        let mut browser = PresetBrowser::new(sender).unwrap();

        // Select Iron (Z=26)
        browser.set_search_query("Iron".to_string());
        assert_eq!(browser.filtered_count(), 1);
        browser.set_selected_index(Some(0));

        // Load should send parameter events
        browser.load_selected().unwrap();

        // Check events were sent
        let mut events = Vec::new();
        while let Ok(event) = receiver.try_recv() {
            events.push(event);
        }

        // Should have: LoadPreset (1 event)
        assert_eq!(events.len(), 1);

        // Check it's a LoadPreset event
        match &events[0] {
            ParamEvent::LoadPreset(ref patch) => {
                assert_eq!(patch.element_atomic_number, 26);
            }
            _ => panic!("Expected LoadPreset"),
        }
    }

    // Legacy API tests
    #[test]
    fn test_legacy_browser_filter() {
        let mut filter = LegacyBrowserFilter::new();
        filter.set_search("test".to_string());
        filter.set_group(Some(1));
        filter.set_sort(SortMode::ByName);
        assert!(filter.is_active());
        filter.clear();
        assert!(!filter.is_active());
    }

    #[test]
    fn test_legacy_sort_mode() {
        assert_eq!(SortMode::default(), SortMode::ByElement);
        assert_eq!(SortMode::ByName, SortMode::ByName);
    }
}
