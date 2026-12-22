//
// Preset Browser View - Preset browsing and management UI
//

#pragma once

#include "vstgui_compat.h"

#include <cviewcontainer.h>
#include <cdrawcontext.h>
#include <crect.h>
#include <cfont.h>
#include <ccolor.h>
#include <cstring.h>
#include <controls/ctextlabel.h>
#include <controls/cbuttons.h>
#include <controls/ctextedit.h>
#include <controls/clistcontrol.h>
#include <controls/coptionmenu.h>
#include <controls/icontrollistener.h>
#include <controls/ccontrol.h>
#include <cvstguitimer.h>
#include <cbitmap.h>
#include <cgradient.h>

#include <string>
#include <vector>
#include <memory>
#include <functional>
#include <array>
#include <optional>
#include <utility>
#include <cstdint>

#include <vstkeycode.h>

namespace PeriodicInstruments {

class PresetListControl;

// Preset entry for display in browser
struct PresetEntry {
    std::string name;
    std::string elementSymbol;
    std::string elementName;
    uint8_t atomicNumber;
    bool isFactory;
    uint8_t group;
    uint8_t period;
    char block;
    std::string author;
    std::vector<std::string> tags;
};

// Filter state
struct BrowserFilter {
    std::optional<uint8_t> group;        // 1-18
    std::optional<uint8_t> period;       // 1-7
    std::optional<char> block;           // 's', 'p', 'd', 'f'
    std::optional<int> category;         // 0-9 (GroupCategory enum)
    std::optional<bool> isFactory;       // true = factory, false = user
    std::string searchQuery;
    
    bool isActive() const {
        return group.has_value() || period.has_value() || block.has_value() || 
               category.has_value() || isFactory.has_value() || !searchQuery.empty();
    }
    
    void clear() {
        group.reset();
        period.reset();
        block.reset();
        category.reset();
        isFactory.reset();
        searchQuery.clear();
    }
};

// Delegate interface for browser events
class IPresetBrowserDelegate {
public:
    virtual ~IPresetBrowserDelegate() = default;
    
    // Called when user selects a preset (single click)
    virtual void onPresetSelected(const PresetEntry& entry, int index) = 0;
    
    // Called when user double-clicks or presses Enter on a preset
    virtual void onPresetLoadRequested(const PresetEntry& entry, int index) = 0;
    
    // Called when user wants to save a new preset
    virtual void onSavePresetRequested() = 0;
    
    // Called when user wants to delete a user preset
    virtual void onDeletePresetRequested(const std::string& fileName) = 0;
    
    // Called when user wants to rename a user preset
    virtual void onRenamePresetRequested(const std::string& oldFileName, const std::string& newName) = 0;
    
    // Called when user wants to duplicate a user preset
    virtual void onDuplicatePresetRequested(const std::string& fileName, const std::string& newName) = 0;
    
    // Called when filter changes
    virtual void onFilterChanged(const BrowserFilter& filter) = 0;
    
    // Called when search query changes
    virtual void onSearchQueryChanged(const std::string& query) = 0;
};

// Main preset browser view
class PresetBrowserView final : public VSTGUI::CViewContainer, public VSTGUI::IControlListener {
public:
    using PresetEntry = PeriodicInstruments::PresetEntry;
    using BrowserFilter = PeriodicInstruments::BrowserFilter;
    using IPresetBrowserDelegate = PeriodicInstruments::IPresetBrowserDelegate;

    PresetBrowserView(const VSTGUI::CRect& size, IPresetBrowserDelegate* delegate);
    ~PresetBrowserView() override;
    
    // Set the list of presets to display
    void setPresets(const std::vector<PresetEntry>& presets);
    
    // Set filter options (populate dropdowns)
    void setAvailableGroups(const std::vector<uint8_t>& groups);
    void setAvailablePeriods(const std::vector<uint8_t>& periods);
    void setAvailableBlocks(const std::vector<char>& blocks);
    void setAvailableCategories(const std::vector<std::pair<int, std::string>>& categories);
    
    // Set current filter state
    void setFilter(const BrowserFilter& filter);
    
    // Get current filter
    const BrowserFilter& getFilter() const { return filter; }
    
    // Get selected preset index
    int getSelectedIndex() const { return selectedIndex; }
    
    // Get selected preset entry
    std::optional<PresetEntry> getSelectedEntry() const;
    
    // Refresh the list display
    void refreshList();
    
    // Show/hide save dialog
    void showSaveDialog(bool show);
    
    // VSTGUI overrides
    void draw(VSTGUI::CDrawContext* context) override;
    int32_t onKeyDown(VstKeyCode& keyCode) override;
    int32_t onKeyUp(VstKeyCode& keyCode) override;
    VSTGUI::CMouseEventResult onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    VSTGUI::CMouseEventResult onMouseUp(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    VSTGUI::CMouseEventResult onMouseMoved(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    void valueChanged(VSTGUI::CControl* pControl) override;
    int32_t controlModifierClicked(VSTGUI::CControl* pControl, VSTGUI::CButtonState button) override;

private:
    friend class PresetListControl;

    // UI creation
    void createUI();
    void createSearchBar();
    void createFilterBar();
    void createPresetList();
    void createSaveDialog();
    
    // Layout
    void layoutUI();
    void layoutSearchBar();
    void layoutFilterBar();
    void layoutPresetList();
    void layoutSaveDialog();
    
    // Filtering
    void applyFilter();
    void rebuildFilteredList();
    
    // Selection
    void selectIndex(int index);
    void loadSelectedPreset();
    
    // Save dialog
    void onSaveDialogOK();
    void onSaveDialogCancel();
    bool validateSaveDialogInput();
    
    // Helpers
    std::string getCategoryDisplayName(int category) const;
    VSTGUI::CColor getCategoryColor(int category) const;
    void updateFilterDropdowns();
    
    // Member variables
    IPresetBrowserDelegate* delegate = nullptr;
    
    // Colors
    VSTGUI::CColor backgroundColor{0x12, 0x12, 0x16, 0xFF};
    VSTGUI::CColor panelColor{0x1A, 0x1A, 0x20, 0xFF};
    VSTGUI::CColor borderColor{0x2A, 0x2A, 0x30, 0xFF};
    VSTGUI::CColor textColor{0xF0, 0xF0, 0xF0, 0xFF};
    VSTGUI::CColor secondaryTextColor{0xB4, 0xB4, 0xBE, 0xFF};
    VSTGUI::CColor accentColor{0x00, 0x7A, 0xCC, 0xFF};
    VSTGUI::CColor selectionColor{0x00, 0x5A, 0x9C, 0xFF};
    VSTGUI::CColor factoryRowColor{0x1E, 0x2A, 0x38, 0xFF};
    VSTGUI::CColor userRowColor{0x2A, 0x1E, 0x38, 0xFF};
    
    // Filter state
    BrowserFilter filter;
    
    // Data
    std::vector<PresetEntry> allPresets;
    std::vector<PresetEntry> filteredPresets;
    int selectedIndex = -1;
    
    // UI Components (owned by view hierarchy, raw pointers)
    VSTGUI::CTextEdit* searchField = nullptr;
    VSTGUI::COptionMenu* groupFilterMenu = nullptr;
    VSTGUI::COptionMenu* periodFilterMenu = nullptr;
    VSTGUI::COptionMenu* blockFilterMenu = nullptr;
    VSTGUI::COptionMenu* categoryFilterMenu = nullptr;
    VSTGUI::COptionMenu* typeFilterMenu = nullptr; // Factory/User/All
    PresetListControl* presetList = nullptr;
    VSTGUI::CViewContainer* saveDialog = nullptr;
    VSTGUI::CTextEdit* saveNameField = nullptr;
    VSTGUI::CTextEdit* saveAuthorField = nullptr;
    VSTGUI::CTextEdit* saveTagsField = nullptr;
    VSTGUI::CTextLabel* resultCountLabel = nullptr;
    
    // List row heights
    static constexpr int ROW_HEIGHT = 36;
    static constexpr int HEADER_HEIGHT = 40;
    static constexpr int SEARCH_BAR_HEIGHT = 44;
    static constexpr int FILTER_BAR_HEIGHT = 44;
    static constexpr int SAVE_DIALOG_WIDTH = 400;
    static constexpr int SAVE_DIALOG_HEIGHT = 280;
    
    // Debounce timer for search
    VSTGUI::CVSTGUITimer* searchDebounceTimer = nullptr;
    std::string pendingSearchQuery;
    
    // Fonts
    VSTGUI::CFontRef titleFont = VSTGUI::kNormalFontBig;
    VSTGUI::CFontRef labelFont = VSTGUI::kNormalFont;
    VSTGUI::CFontRef smallFont = VSTGUI::kNormalFontSmall;
    VSTGUI::CFontRef monoFont = VSTGUI::kSystemFont;
};

} // namespace PeriodicInstruments