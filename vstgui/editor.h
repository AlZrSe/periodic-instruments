//
// Periodic Instruments VSTGUI Editor
// Main editor class that wraps VSTGUI frame and handles parameter synchronization
// Uses composition instead of inheriting from CFrame (which is final in VSTGUI 4.10)
//

#pragma once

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

#include <memory>
#include <array>
#include <functional>
#include <string>
#include <unordered_map>

// Forward declarations
class PeriodicTableView;
class KnobControl;
class ElementDetailView;
class PresetBrowserView;
class SettingsView;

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

// Custom view container that handles keyboard events
class EditorViewContainer final : public VSTGUI::CViewContainer {
public:
    EditorViewContainer(const VSTGUI::CRect& size, PeriodicInstrumentsEditor* editor);
    ~EditorViewContainer() override = default;
    
    int32_t onKeyDown(VstKeyCode& keyCode) override;
    int32_t onKeyUp(VstKeyCode& keyCode) override;
    
private:
    PeriodicInstrumentsEditor* editor;
};

// Main editor class - uses composition instead of inheriting from CFrame
class PeriodicInstrumentsEditor final : public VSTGUI::IControlListener {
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
    bool onKeyDown(VSTGUI::VstKeyCode& keyCode);
    bool onKeyUp(VSTGUI::VstKeyCode& keyCode);
    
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

private:
    // Private constructor - use create()
    PeriodicInstrumentsEditor(const EditorConfig& config);
    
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
    void updateLayoutForSize(const VSTGUI::CRect& size);
    
    // Parameter sync
    void syncParameterToUI(int32_t paramID, float value);
    void syncUIToParameter(int32_t paramID, float value);
    
    // Keyboard navigation
    bool handlePeriodicTableKeyDown(VSTGUI::VstKeyCode& keyCode);
    bool handleGlobalKeyDown(VSTGUI::VstKeyCode& keyCode);
    
    // Focus management
    void updateFocusChain();
    
    // Member variables
    EditorConfig config;
    VSTGUI::CFrame* frame = nullptr;
    std::unique_ptr<EditorViewContainer> rootView;
    
    // Screen management
    ScreenID currentScreen = kScreenPeriodicTable;
    std::unique_ptr<VSTGUI::CViewContainer> screens[kNumScreens];
    VSTGUI::CViewContainer* navBar = nullptr;
    
    // Periodic table
    std::unique_ptr<PeriodicTableView> periodicTableView;
    uint8_t selectedElement = 1;  // Hydrogen
    
    // Element detail
    std::unique_ptr<ElementDetailView> elementDetailView;
    
    // Preset browser
    std::unique_ptr<PresetBrowserView> presetBrowserView;
    
    // Settings
    std::unique_ptr<SettingsView> settingsView;
    
    // Macro knobs (indexed by ParameterID)
    std::unique_ptr<KnobControl> knobControls[kNumParameters];
    
    // Navigation buttons
    std::array<std::unique_ptr<VSTGUI::CControl>, kNumScreens> navButtons;
    
    // Focus tracking
    VSTGUI::CControl* focusedControl = nullptr;
    
    // Animation timer for selection highlight
    std::unique_ptr<VSTGUI::CVSTGUITimer> highlightTimer;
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