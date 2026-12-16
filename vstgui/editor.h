//
// Periodic Instruments VSTGUI Editor
// Main editor class that wraps VSTGUI frame and handles parameter synchronization
// Uses composition instead of inheriting from CFrame (which is final in VSTGUI 4.10)
//

#pragma once

#include "vstgui_compat.h"

#include <cframe.h>
#include <cviewcontainer.h>
#include <cdrawcontext.h>
#include <cpoint.h>
#include <crect.h>
#include <cbitmap.h>
#include <cfont.h>
#include <ccolor.h>
#include <cvstguitimer.h>
#include <platform/iplatformframe.h>
#include <platform/iplatformframecallback.h>
#include <vstkeycode.h>
#include <cdrawdefs.h>
#include <controls/ccontrol.h>
#include <controls/icontrollistener.h>
#include <controls/ctextlabel.h>
#include <controls/cbuttons.h>
#include <controls/coptionmenu.h>
#include <controls/cknob.h>
#include <cstring.h>

#include <string>
#include <sstream>
#include <iomanip>
#include <memory>
#include <array>
#include <functional>
#include <unordered_map>

// Include view headers for full definitions
#include "periodic_table_view.h"
#include "knob_control.h"
#include "element_detail_view.h"
#include "preset_browser_view.h"
#include "settings_view.h"

// Rust callback function declarations (defined in Rust, called from C++)
extern "C" {
    void on_parameter_change(int32_t param_id, float normalized_value);
    void on_parameter_begin_edit(int32_t param_id);
    void on_parameter_end_edit(int32_t param_id);
    void on_element_selected(uint8_t atomic_number);
    void on_screen_changed(int32_t screen_id);
    float get_parameter_value(int32_t param_id);
}

namespace PeriodicInstruments {

// Parameter IDs (matching Rust side - PeriodicInstrumentsParams)
// 0: Master Gain, 1: Element Selector, 2: Mass, 3: Reactivity, 4: State, 5: Radiance
enum ParameterID : int32_t {
    kParamMasterGain      = 0,
    kParamElementSelector = 1,
    kParamMass            = 2,
    kParamReactivity      = 3,
    kParamState           = 4,
    kParamRadiance        = 5,
    kNumParameters        = 6
};

// Screen IDs
enum ScreenID : int32_t {
    kScreenPeriodicTable = 0,
    kScreenElementDetail = 1,
    kScreenPresetBrowser = 2,
    kScreenSettings      = 3,
    kNumScreens          = 4
};

// Editor configuration
struct EditorConfig {
    int32_t width = 1200;
    int32_t height = 800;
    int32_t minWidth = 800;
    int32_t minHeight = 600;
    int32_t maxWidth = 1920;
    int32_t maxHeight = 1200;
    double scaleFactor = 1.0;
};

// Forward declaration
class PeriodicInstrumentsEditor;

// Custom view container that handles keyboard events
class EditorViewContainer final : public VSTGUI::CViewContainer {
public:
    EditorViewContainer(const VSTGUI::CRect& size, class PeriodicInstrumentsEditor* editor);
    ~EditorViewContainer() override = default;
    
    int32_t onKeyDown(::VstKeyCode& keyCode) override;
    int32_t onKeyUp(::VstKeyCode& keyCode) override;
    
private:
    class PeriodicInstrumentsEditor* editor;
};

// Custom deleter for VSTGUI views that use forget() instead of delete
template<typename T>
struct VSTGUICustomDeleter {
    void operator()(T* ptr) const {
        if (ptr) ptr->forget();
    }
};

template<typename T>
using VSTGUIUniquePtr = std::unique_ptr<T, VSTGUICustomDeleter<T>>;

// Main editor class - uses composition instead of inheriting from CFrame
class PeriodicInstrumentsEditor final : public VSTGUI::IControlListener, 
                                         public VSTGUI::VSTGUIEditorInterface,
                                         public PresetBrowserView::IPresetBrowserDelegate {
public:
    // Get current view size
    VSTGUI::CRect getViewSize() const { return VSTGUI::CRect(0, 0, config.width, config.height); }
public:
    // Factory function for VST3
    static PeriodicInstrumentsEditor* create(void* parentWindow, const EditorConfig& config);
    
    // Destructor
    ~PeriodicInstrumentsEditor();
    
    // Frame management
    bool open(void* parent, VSTGUI::IPlatformFrameCallback* callback);
    void close();
    void setSize(const VSTGUI::CRect& newSize);
    void getSize(VSTGUI::CRect& size) const;
    void onWheel(const VSTGUI::CPoint& where, const VSTGUI::CMouseWheelAxis& axis, float distance, const VSTGUI::CButtonState& buttons);
    int32_t onKeyDown(::VstKeyCode& keyCode);
    int32_t onKeyUp(::VstKeyCode& keyCode);
    
    // IControlListener
    void valueChanged(VSTGUI::CControl* pControl) override;
    int32_t controlModifierClicked(VSTGUI::CControl* pControl, VSTGUI::CButtonState button) override;
    void controlBeginEdit(VSTGUI::CControl* pControl) override;
    void controlEndEdit(VSTGUI::CControl* pControl) override;
    
    // Parameter synchronization from host
    void setParameterValue(int32_t paramID, float normalizedValue);
    void setAllParameterValues(const std::array<float, kNumParameters>& values);
    
    // Screen navigation
    void showScreen(ScreenID screenID);
    ScreenID getCurrentScreen() const { return currentScreen; }
    
    // Element selection
    void setSelectedElement(uint8_t atomicNumber);
    uint8_t getSelectedElement() const { return selectedElement; }
    
    // High DPI support
    void setScaleFactor(double factor);
    
    // Access to subviews for testing
    PeriodicTableView* getPeriodicTableView() { return periodicTableView.get(); }
    ElementDetailView* getElementDetailView() { return elementDetailView.get(); }
    PresetBrowserView* getPresetBrowserView() { return presetBrowserView.get(); }
    SettingsView* getSettingsView() { return settingsView.get(); }
    
    // Knob controls (indexed by ParameterID)
    KnobControl* getKnobControl(int32_t paramID);
    
    // Get root view
    EditorViewContainer* getRootView() { return rootView.get(); }
    
    // VSTGUIEditorInterface
    void setFrame(VSTGUI::CFrame* f);
    void doIdleStuff() override;
    int32_t getKnobMode() const override;
    bool beforeSizeChange(const VSTGUI::CRect& newSize, const VSTGUI::CRect& oldSize) override;
    VSTGUI::CFrame* getFrame() const override;

    // IPresetBrowserDelegate implementation
    void onPresetSelected(const PresetBrowserView::PresetEntry& entry, int index) override;
    void onPresetLoadRequested(const PresetBrowserView::PresetEntry& entry, int index) override;
    void onSavePresetRequested() override;
    void onDeletePresetRequested(const std::string& fileName) override;
    void onRenamePresetRequested(const std::string& oldFileName, const std::string& newName) override;
    void onDuplicatePresetRequested(const std::string& fileName, const std::string& newName) override;
    void onFilterChanged(const PresetBrowserView::BrowserFilter& filter) override;
    void onSearchQueryChanged(const std::string& query) override;

public:
    // Constructor
    explicit PeriodicInstrumentsEditor(const EditorConfig& config);
    
    // Initialize UI components
    void initializeUI();
    void createPeriodicTableScreen();
    void createElementDetailScreen();
    void createPresetBrowserScreen();
    void createSettingsScreen();
    void createNavBar();
    void createMacroKnobs();
    
    // Layout helpers
    void layoutPeriodicTableScreen();
    void layoutElementDetailScreen();
    void layoutPresetBrowserScreen();
    void layoutSettingsScreen();
    void layoutMacroKnobs();
    void updateLayoutForSize(const VSTGUI::CRect& size);
    
    // Parameter sync
    void syncParameterToUI(int32_t paramID, float value);
    void syncUIToParameter(int32_t paramID, float value);
    
    // Keyboard navigation
    bool handlePeriodicTableKeyDown(::VstKeyCode& keyCode);
    bool handleGlobalKeyDown(::VstKeyCode& keyCode);
    
    // Focus management
    void updateFocusChain();
    
    // Preset browser helpers
    void refreshPresetBrowser();
    void populatePresetBrowser();
    PresetBrowserView::PresetEntry createPresetEntryFromFactory(uint8_t atomicNumber);
    PresetBrowserView::PresetEntry createPresetEntryFromUser(const std::string& fileName, const std::string& name, const std::string& author, uint8_t atomicNumber, const std::string& symbol, const std::string& elementName, uint8_t group, uint8_t period, char block, const std::vector<std::string>& tags);
    
    // Member variables
    EditorConfig config;
    VSTGUI::CFrame* frame = nullptr;
    VSTGUIUniquePtr<EditorViewContainer> rootView;
    
    // Screen management
    ScreenID currentScreen = kScreenPeriodicTable;
    VSTGUIUniquePtr<VSTGUI::CViewContainer> screens[kNumScreens];
    VSTGUIUniquePtr<VSTGUI::CViewContainer> navBar;
    
    // Periodic table
    VSTGUIUniquePtr<PeriodicTableView> periodicTableView;
    uint8_t selectedElement = 1;  // Hydrogen
    
    // Element detail
    VSTGUIUniquePtr<ElementDetailView> elementDetailView;
    
    // Preset browser
    VSTGUIUniquePtr<PresetBrowserView> presetBrowserView;
    
    // Settings
    VSTGUIUniquePtr<SettingsView> settingsView;
    
    // Macro knobs (indexed by ParameterID)
    VSTGUIUniquePtr<KnobControl> knobControls[kNumParameters];
    
    // Navigation buttons
    std::array<VSTGUIUniquePtr<VSTGUI::CControl>, kNumScreens> navButtons;
    
    // Focus tracking
    VSTGUI::CControl* focusedControl = nullptr;
    
    // Animation timer for selection highlight
    VSTGUIUniquePtr<VSTGUI::CVSTGUITimer> highlightTimer;
    bool highlightActive = false;
};

// C interface for FFI (using size_t as opaque handle)
extern "C" {
    // Creates the editor and returns opaque handle (size_t)
    size_t periodic_instruments_editor_create(void* parentWindow, int32_t width, int32_t height, double scaleFactor);
    
    // Destroys the editor
    void periodic_instruments_editor_destroy(size_t handle);
    
    // Sets parameter value from host
    void periodic_instruments_editor_set_parameter(size_t handle, int32_t paramID, float normalizedValue);
    
    // Gets current screen
    int32_t periodic_instruments_editor_get_screen(size_t handle);
    
    // Sets current screen
    void periodic_instruments_editor_set_screen(size_t handle, int32_t screenID);
    
    // Gets selected element
    uint8_t periodic_instruments_editor_get_selected_element(size_t handle);
    
    // Sets selected element
    void periodic_instruments_editor_set_selected_element(size_t handle, uint8_t atomicNumber);
    
    // Sets scale factor
    void periodic_instruments_editor_set_scale_factor(size_t handle, double factor);
}

} // namespace PeriodicInstruments