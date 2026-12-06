//
// Periodic Instruments VSTGUI Editor Implementation
// Uses composition: contains CFrame* instead of inheriting from CFrame
//

#include "editor.h"
#include "periodic_table_view.h"
#include "knob_control.h"
#include "element_detail_view.h"
#include "preset_browser_view.h"
#include "settings_view.h"

#include <cframe.h>
#include <cviewcontainer.h>
#include <controls/ccontrol.h>
#include <controls/ctextlabel.h>
#include <controls/cbuttons.h>
#include <controls/cknob.h>
#include <cdrawcontext.h>
#include <cpoint.h>
#include <crect.h>
#include <cbitmap.h>
#include <cfont.h>
#include <ccolor.h>
#include <cvstguitimer.h>
#include <drawdefs.h>
#include <platform/iplatformframe.h>
#include <platform/win32/win32frame.h>
#include <platform/mac/cocoaframe.h>
#include <platform/linux/x11frame.h>
#include <platform/linux/waylandframe.h>
#include <platform/iplatformframecallback.h>

#include <algorithm>
#include <cmath>
#include <memory>
#include <unordered_map>

namespace PeriodicInstruments {

// EditorViewContainer implementation
EditorViewContainer::EditorViewContainer(const VSTGUI::CRect& size, PeriodicInstrumentsEditor* editor)
    : VSTGUI::CViewContainer(size)
    , editor(editor) {
    setMouseEnabled(true);
    setMouseableArea(size);
    setWantFocus(true);
}

int32_t EditorViewContainer::onKeyDown(VSTGUI::VstKeyCode& keyCode) {
    if (editor) {
        return editor->onKeyDown(keyCode) ? 1 : 0;
    }
    return 0;
}

int32_t EditorViewContainer::onKeyUp(VSTGUI::VstKeyCode& keyCode) {
    if (editor) {
        return editor->onKeyUp(keyCode) ? 1 : 0;
    }
    return 0;
}

// Static instance for C interface
static std::unordered_map<size_t, PeriodicInstrumentsEditor*> gEditorHandles;
static size_t gNextHandle = 1;

// C interface implementation
extern "C" {

size_t periodic_instruments_editor_create(void* parentWindow, int32_t width, int32_t height, double scaleFactor) {
    EditorConfig config;
    config.width = width;
    config.height = height;
    config.scaleFactor = scaleFactor;
    
    auto* editor = new PeriodicInstrumentsEditor(config);
    if (!editor) {
        return 0;
    }
    
    size_t handle = gNextHandle++;
    gEditorHandles[handle] = editor;
    return handle;
}

void periodic_instruments_editor_destroy(size_t handle) {
    auto it = gEditorHandles.find(handle);
    if (it != gEditorHandles.end()) {
        delete it->second;
        gEditorHandles.erase(it);
    }
}

void periodic_instruments_editor_set_parameter(size_t handle, int32_t paramID, float normalizedValue) {
    auto it = gEditorHandles.find(handle);
    if (it != gEditorHandles.end()) {
        it->second->setParameterValue(paramID, normalizedValue);
    }
}

int32_t periodic_instruments_editor_get_screen(size_t handle) {
    auto it = gEditorHandles.find(handle);
    if (it != gEditorHandles.end()) {
        return static_cast<int32_t>(it->second->getCurrentScreen());
    }
    return 0;
}

void periodic_instruments_editor_set_screen(size_t handle, int32_t screenID) {
    auto it = gEditorHandles.find(handle);
    if (it != gEditorHandles.end()) {
        it->second->showScreen(static_cast<ScreenID>(screenID));
    }
}

uint8_t periodic_instruments_editor_get_selected_element(size_t handle) {
    auto it = gEditorHandles.find(handle);
    if (it != gEditorHandles.end()) {
        return it->second->getSelectedElement();
    }
    return 1;
}

void periodic_instruments_editor_set_selected_element(size_t handle, uint8_t atomicNumber) {
    auto it = gEditorHandles.find(handle);
    if (it != gEditorHandles.end()) {
        it->second->setSelectedElement(atomicNumber);
    }
}

void periodic_instruments_editor_set_scale_factor(size_t handle, double factor) {
    auto it = gEditorHandles.find(handle);
    if (it != gEditorHandles.end()) {
        it->second->setScaleFactor(factor);
    }
}

} // extern "C"

// PeriodicInstrumentsEditor implementation

PeriodicInstrumentsEditor* PeriodicInstrumentsEditor::create(void* parentWindow, const EditorConfig& config) {
    auto* editor = new PeriodicInstrumentsEditor(config);
    if (!editor->open(nullptr, nullptr)) { // parent will be set via open()
        delete editor;
        return nullptr;
    }
    return editor;
}

PeriodicInstrumentsEditor::PeriodicInstrumentsEditor(const EditorConfig& config)
    : config(config)
    , frame(nullptr)
    , rootView(nullptr)
    , config(config) {
    
    // Set background color will be applied to root view
    // Initialize UI
    initializeUI();
}

PeriodicInstrumentsEditor::~PeriodicInstrumentsEditor() {
    // Clean up timer
    if (highlightTimer) {
        highlightTimer->stop();
        highlightTimer.reset();
    }
    
    // Clean up views
    periodicTableView.reset();
    elementDetailView.reset();
    presetBrowserView.reset();
    settingsView.reset();
    
    for (auto& knob : knobControls) {
        knob.reset();
    }
    
    for (auto& screen : screens) {
        screen.reset();
    }
    
    rootView.reset();
    
    // Clean up frame
    if (frame) {
        frame->close();
        frame->forget();
        frame = nullptr;
    }
}

bool PeriodicInstrumentsEditor::open(void* parent, VSTGUI::IPlatformFrameCallback* callback) {
    // Create platform-specific frame
    VSTGUI::IPlatformFrame* platformFrame = nullptr;
    
#if VSTGUI_WIN32
    platformFrame = new VSTGUI::Win32Frame(this, static_cast<HWND>(parent));
#elif VSTGUI_MAC
    platformFrame = new VSTGUI::CocoaFrame(this, static_cast<NSView*>(parent));
#elif VSTGUI_LINUX
    // Try Wayland first, fall back to X11
    #ifdef VSTGUI_WAYLAND
        platformFrame = new VSTGUI::WaylandFrame(this, parent);
    #else
        platformFrame = new VSTGUI::X11Frame(this, parent);
    #endif
#endif
    
    if (!platformFrame) {
        return false;
    }
    
    // Create CFrame with our root view as content
    if (!rootView) {
        return false;
    }
    
    frame = new VSTGUI::CFrame(VSTGUI::CRect(0, 0, config.width, config.height), rootView.get(), platformFrame);
    
    if (!frame) {
        return false;
    }
    
    // Set background color
    frame->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF)); // Dark background
    
    // Open the frame
    VSTGUI::PlatformType platformType = VSTGUI::kDefaultNative;
    bool result = frame->open(parent, VSTGUI::kDefaultNative, nullptr);
    
    if (result) {
        // Set initial size
        VSTGUI::CRect size(0, 0, config.width, config.height);
        frame->setSize(config.width, config.height);
        
        // Apply scale factor
        if (config.scaleFactor != 1.0) {
            frame->setScaleFactor(config.scaleFactor);
        }
        
        // Initial parameter sync
        std::array<float, kNumParameters> values;
        for (int i = 0; i < kNumParameters; ++i) {
            values[i] = get_parameter_value(i);
        }
        setAllParameterValues(values);
    }
    
    return result;
}

void PeriodicInstrumentsEditor::close() {
    if (frame) {
        frame->close();
        frame->forget();
        frame = nullptr;
    }
}

void PeriodicInstrumentsEditor::setSize(const VSTGUI::CRect& newSize) {
    if (frame) {
        frame->setSize(newSize.getWidth(), newSize.getHeight());
    }
    updateLayoutForSize(newSize);
}

void PeriodicInstrumentsEditor::getSize(VSTGUI::CRect& size) const {
    if (frame) {
        frame->getSize(size);
    } else {
        size = VSTGUI::CRect(0, 0, config.width, config.height);
    }
}

void PeriodicInstrumentsEditor::onWheel(const VSTGUI::CPoint& where, const VSTGUI::CMouseWheelAxis& axis, float distance, const VSTGUI::CButtonState& buttons) {
    // Forward to current screen
    if (currentScreen < kNumScreens && screens[currentScreen]) {
        screens[currentScreen]->onWheel(where, axis, distance, buttons);
    }
}

bool PeriodicInstrumentsEditor::onKeyDown(VSTGUI::VstKeyCode& keyCode) {
    // Try global shortcuts first
    if (handleGlobalKeyDown(keyCode)) {
        return true;
    }
    
    // Try screen-specific handling
    if (currentScreen == kScreenPeriodicTable) {
        if (handlePeriodicTableKeyDown(keyCode)) {
            return true;
        }
    }
    
    // Default handling
    return false;
}

bool PeriodicInstrumentsEditor::onKeyUp(VSTGUI::VstKeyCode& keyCode) {
    return false;
}

void PeriodicInstrumentsEditor::valueChanged(VSTGUI::CControl* pControl) {
    int32_t paramID = pControl->getTag();
    if (paramID >= 0 && paramID < kNumParameters) {
        float value = pControl->getValue();
        on_parameter_change(paramID, value);
    }
}

int32_t PeriodicInstrumentsEditor::controlModifierClicked(VSTGUI::CControl* pControl, VSTGUI::CButtonState button) {
    // Handle modifier clicks (e.g., Ctrl+Click to reset)
    if (button.isControlSet()) {
        int32_t paramID = pControl->getTag();
        if (paramID >= 1 && paramID < kNumParameters) { // Don't reset element selector
            float defaultValue = 0.5f;
            pControl->setValue(defaultValue);
            on_parameter_change(paramID, defaultValue);
            return VSTGUI::kMouseEventHandled;
        }
    }
    return VSTGUI::kMouseEventNotHandled;
}

void PeriodicInstrumentsEditor::controlBeginEdit(VSTGUI::CControl* pControl) {
    on_parameter_begin_edit(pControl->getTag());
}

void PeriodicInstrumentsEditor::controlEndEdit(VSTGUI::CControl* pControl) {
    on_parameter_end_edit(pControl->getTag());
}

void PeriodicInstrumentsEditor::setParameterValue(int32_t paramID, float normalizedValue) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    
    // Update UI control
    if (knobControls[paramID]) {
        knobControls[paramID]->setValueNormalized(normalizedValue);
    }
    
    // Special handling for element selector
    if (paramID == kParamElementSelector) {
        uint8_t atomicNumber = static_cast<uint8_t>(std::round(normalizedValue * 93.0f)) + 1;
        atomicNumber = std::clamp(atomicNumber, uint8_t(1), uint8_t(94));
        setSelectedElement(atomicNumber);
    }
}

void PeriodicInstrumentsEditor::setAllParameterValues(const std::array<float, kNumParameters>& values) {
    for (int i = 0; i < kNumParameters; ++i) {
        setParameterValue(i, values[i]);
    }
}

void PeriodicInstrumentsEditor::showScreen(ScreenID screenID) {
    if (screenID >= kNumScreens || screenID == currentScreen) return;
    
    // Hide current screen
    if (screens[currentScreen]) {
        screens[currentScreen]->setVisible(false);
    }
    
    // Update nav button states
    for (int i = 0; i < kNumScreens; ++i) {
        if (navButtons[i]) {
            navButtons[i]->setValue(i == screenID ? 1.0f : 0.0f);
        }
    }
    
    // Show new screen
    currentScreen = screenID;
    if (screens[currentScreen]) {
        screens[currentScreen]->setVisible(true);
        screens[currentScreen]->setMouseEnabled(true);
        screens[currentScreen]->setMouseableArea(screens[currentScreen]->getViewSize());
        // Bring to front
        if (rootView) {
            rootView->addView(screens[currentScreen].get());
        }
    }
    
    // Update focus chain
    updateFocusChain();
    
    // Notify Rust
    on_screen_changed(static_cast<int32_t>(screenID));
    
    // Trigger layout update
    if (frame) {
        frame->invalid();
    }
}

void PeriodicInstrumentsEditor::setSelectedElement(uint8_t atomicNumber) {
    atomicNumber = std::clamp(atomicNumber, uint8_t(1), uint8_t(94));
    
    if (selectedElement == atomicNumber) return;
    
    selectedElement = atomicNumber;
    
    // Update periodic table view
    if (periodicTableView) {
        periodicTableView->setSelectedElement(atomicNumber);
    }
    
    // Update element detail view
    if (elementDetailView) {
        elementDetailView->setElement(atomicNumber);
    }
    
    // Update parameter
    float normalizedValue = (atomicNumber - 1) / 93.0f;
    on_parameter_change(kParamElementSelector, normalizedValue);
    on_element_selected(atomicNumber);
    
    // Trigger highlight animation
    if (highlightTimer) {
        highlightTimer->stop();
    }
    highlightActive = true;
    highlightTimer = std::make_unique<VSTGUI::CVSTGUITimer>([this](VSTGUI::CVSTGUITimer* timer) {
        highlightActive = false;
        timer->stop();
        timer->forget();
        if (frame) frame->invalid();
    }, 150, true); // 150ms highlight
    
    if (frame) frame->invalid();
}

void PeriodicInstrumentsEditor::setScaleFactor(double factor) {
    config.scaleFactor = factor;
    if (frame) {
        frame->setScaleFactor(factor);
    }
    if (frame) frame->invalid();
}

KnobControl* PeriodicInstrumentsEditor::getKnobControl(int32_t paramID) {
    if (paramID >= 0 && paramID < kNumParameters) {
        return knobControls[paramID].get();
    }
    return nullptr;
}

void PeriodicInstrumentsEditor::initializeUI() {
    // Create root view container
    rootView = std::make_unique<EditorViewContainer>(VSTGUI::CRect(0, 0, config.width, config.height), this);
    rootView->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    rootView->setMouseEnabled(true);
    rootView->setMouseableArea(VSTGUI::CRect(0, 0, config.width, config.height));
    rootView->setWantFocus(true);
    
    // Create all screens
    createPeriodicTableScreen();
    createElementDetailScreen();
    createPresetBrowserScreen();
    createSettingsScreen();
    
    // Create navigation bar
    createNavBar();
    
    // Create macro knobs
    createMacroKnobs();
    
    // Show default screen
    showScreen(kScreenPeriodicTable);
    
    // Initial layout
    VSTGUI::CRect size(0, 0, config.width, config.height);
    updateLayoutForSize(size);
}

void PeriodicInstrumentsEditor::createPeriodicTableScreen() {
    auto container = std::make_unique<VSTGUI::CViewContainer>(getViewSize());
    container->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    
    // Create periodic table view
    periodicTableView = std::make_unique<PeriodicTableView>(VSTGUI::CRect(20, 60, 1160, 720));
    periodicTableView->setListener(this);
    periodicTableView->setSelectedElement(selectedElement);
    container->addView(periodicTableView.get());
    
    // Add title
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 10, 500, 40), VSTGUI::UTF8String("Periodic Instruments"));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 24, VSTGUI::kBoldFace)));
    container->addView(title);
    
    // Add element info label
    VSTGUI::UTF8String infoText = "Select an element";
    auto infoLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 40, 500, 55), VSTGUI::UTF8String(infoText));
    infoLabel->setFontColor(VSTGUI::CColor(0xC8, 0xC8, 0xD2, 0xFF));
    infoLabel->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 14)));
    infoLabel->setTag(1000); // Tag for updates
    container->addView(infoLabel);
    
    screens[kScreenPeriodicTable] = std::move(container);
    if (rootView) rootView->addView(screens[kScreenPeriodicTable].get());
}

void PeriodicInstrumentsEditor::createElementDetailScreen() {
    auto container = std::make_unique<VSTGUI::CViewContainer>(getViewSize());
    container->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    
    elementDetailView = std::make_unique<ElementDetailView>(VSTGUI::CRect(20, 60, 1160, 720));
    elementDetailView->setListener(this);
    container->addView(elementDetailView.get());
    
    // Back button
    auto backButton = new VSTGUI::CButtons(VSTGUI::CRect(20, 10, 100, 40), this, 2000);
    backButton->setButtonText(VSTGUI::UTF8String("Back"));
    backButton->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 14)));
    container->addView(backButton);
    
    // Title
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(130, 10, 500, 40), VSTGUI::UTF8String("Element Detail"));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 24, VSTGUI::kBoldFace)));
    container->addView(title);
    
    screens[kScreenElementDetail] = std::move(container);
    if (rootView) rootView->addView(screens[kScreenElementDetail].get());
    screens[kScreenElementDetail]->setVisible(false);
}

void PeriodicInstrumentsEditor::createPresetBrowserScreen() {
    auto container = std::make_unique<VSTGUI::CViewContainer>(getViewSize());
    container->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    
    presetBrowserView = std::make_unique<PresetBrowserView>(VSTGUI::CRect(20, 60, 1160, 720));
    container->addView(presetBrowserView.get());
    
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 10, 500, 40), VSTGUI::UTF8String("Preset Browser"));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 24, VSTGUI::kBoldFace)));
    container->addView(title);
    
    screens[kScreenPresetBrowser] = std::move(container);
    if (rootView) rootView->addView(screens[kScreenPresetBrowser].get());
    screens[kScreenPresetBrowser]->setVisible(false);
}

void PeriodicInstrumentsEditor::createSettingsScreen() {
    auto container = std::make_unique<VSTGUI::CViewContainer>(getViewSize());
    container->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    
    settingsView = std::make_unique<SettingsView>(VSTGUI::CRect(20, 60, 1160, 720));
    container->addView(settingsView.get());
    
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 10, 500, 40), VSTGUI::UTF8String("Settings"));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 24, VSTGUI::kBoldFace)));
    container->addView(title);
    
    screens[kScreenSettings] = std::move(container);
    if (rootView) rootView->addView(screens[kScreenSettings].get());
    screens[kScreenSettings]->setVisible(false);
}

void PeriodicInstrumentsEditor::createNavBar() {
    navBar = new VSTGUI::CViewContainer(VSTGUI::CRect(0, config.height - 50, config.width, config.height));
    navBar->setBackgroundColor(VSTGUI::CColor(0x0E, 0x0E, 0x12, 0xFF));
    
    const char* screenNames[kNumScreens] = {"Table", "Detail", "Presets", "Settings"};
    int32_t buttonWidth = config.width / kNumScreens;
    
    for (int i = 0; i < kNumScreens; ++i) {
        auto button = new VSTGUI::CButtons(
            VSTGUI::CRect(i * buttonWidth, 0, (i + 1) * buttonWidth, 50),
            this, 3000 + i
        );
        button->setButtonText(VSTGUI::UTF8String(screenNames[i]));
        button->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 12)));
        button->setTransparency(true);
        button->setStyle(VSTGUI::CButtons::kRoundRect);
        navButtons[i] = std::unique_ptr<VSTGUI::CControl>(button);
        navBar->addView(button);
    }
    
    // Set first button as selected
    navButtons[0]->setValue(1.0f);
    
    if (rootView) rootView->addView(navBar);
}

void PeriodicInstrumentsEditor::createMacroKnobs() {
    // Knob names for parameters 2,3,4,5 (Mass, Reactivity, State, Radiance)
    const char* macroKnobNames[4] = {"Mass", "Reactivity", "State", "Radiance"};
    int32_t knobSize = 64;
    int32_t startX = config.width - 80 - (knobSize + 10) * 4;
    int32_t startY = config.height - 120;
    
    // Create macro knobs (parameters 2-5)
    for (int i = 0; i < 4; ++i) {
        int paramID = kParamMass + i; // 2, 3, 4, 5
        auto knob = std::make_unique<KnobControl>(
            VSTGUI::CRect(startX + i * (knobSize + 10), startY,
                         startX + i * (knobSize + 10) + knobSize, startY + knobSize),
            this, paramID, macroKnobNames[i]
        );
        knob->setValueNormalized(0.5f); // Default value
        knob->setShowValue(true);
        knob->setValueFormat(KnobControl::ValueFormat::Linear);
        knobControls[paramID] = std::move(knob);
        if (rootView) rootView->addView(knobControls[paramID].get());
    }
    
    // Master Gain (Parameter 0) - larger, positioned differently
    auto gainKnob = std::make_unique<KnobControl>(
        VSTGUI::CRect(config.width - 150, 60, config.width - 50, 160),
        this, kParamMasterGain, "Gain"
    );
    gainKnob->setValueNormalized(0.5f);
    gainKnob->setShowValue(true);
    gainKnob->setValueFormat(KnobControl::ValueFormat::dB);
    knobControls[kParamMasterGain] = std::move(gainKnob);
    if (rootView) rootView->addView(knobControls[kParamMasterGain].get());
}

void PeriodicInstrumentsEditor::layoutPeriodicTableScreen() {
    if (!screens[kScreenPeriodicTable]) return;
    
    VSTGUI::CRect bounds = getViewSize();
    int32_t margin = 20;
    int32_t navBarHeight = 50;
    int32_t knobAreaHeight = 100;
    
    // Update periodic table view size
    if (periodicTableView) {
        VSTGUI::CRect tableRect(margin, 60, 
                               bounds.right - margin - 200, // Leave space for knobs
                               bounds.bottom - navBarHeight - margin);
        periodicTableView->setViewSize(tableRect);
        periodicTableView->setMouseableArea(tableRect);
    }
    
    // Update info label
    if (auto* label = dynamic_cast<VSTGUI::CTextLabel*>(screens[kScreenPeriodicTable]->getViewWithTag(1000))) {
        label->setViewSize(VSTGUI::CRect(margin, 40, bounds.right - margin, 55));
    }
}

void PeriodicInstrumentsEditor::layoutElementDetailScreen() {
    if (!screens[kScreenElementDetail]) return;
    
    VSTGUI::CRect bounds = getViewSize();
    int32_t margin = 20;
    int32_t navBarHeight = 50;
    
    if (elementDetailView) {
        VSTGUI::CRect detailRect(margin, 60, bounds.right - margin, bounds.bottom - navBarHeight - margin);
        elementDetailView->setViewSize(detailRect);
        elementDetailView->setMouseableArea(detailRect);
    }
}

void PeriodicInstrumentsEditor::layoutPresetBrowserScreen() {
    if (!screens[kScreenPresetBrowser]) return;
    
    VSTGUI::CRect bounds = getViewSize();
    int32_t margin = 20;
    int32_t navBarHeight = 50;
    
    if (presetBrowserView) {
        VSTGUI::CRect browserRect(margin, 60, bounds.right - margin, bounds.bottom - navBarHeight - margin);
        presetBrowserView->setViewSize(browserRect);
        presetBrowserView->setMouseableArea(browserRect);
    }
}

void PeriodicInstrumentsEditor::layoutSettingsScreen() {
    if (!screens[kScreenSettings]) return;
    
    VSTGUI::CRect bounds = getViewSize();
    int32_t margin = 20;
    int32_t navBarHeight = 50;
    
    if (settingsView) {
        VSTGUI::CRect settingsRect(margin, 60, bounds.right - margin, bounds.bottom - navBarHeight - margin);
        settingsView->setViewSize(settingsRect);
        settingsView->setMouseableArea(settingsRect);
    }
}

void PeriodicInstrumentsEditor::updateLayoutForSize(const VSTGUI::CRect& size) {
    config.width = static_cast<int32_t>(size.getWidth());
    config.height = static_cast<int32_t>(size.getHeight());
    
    // Update all screens
    layoutPeriodicTableScreen();
    layoutElementDetailScreen();
    layoutPresetBrowserScreen();
    layoutSettingsScreen();
    
    // Update nav bar
    if (navBar) {
        navBar->setViewSize(VSTGUI::CRect(0, config.height - 50, config.width, config.height));
        int32_t buttonWidth = config.width / kNumScreens;
        for (int i = 0; i < kNumScreens; ++i) {
            if (navButtons[i]) {
                navButtons[i]->setViewSize(VSTGUI::CRect(i * buttonWidth, 0, (i + 1) * buttonWidth, 50));
            }
        }
    }
    
    // Update knob positions
    int32_t knobSize = 64;
    int32_t startX = config.width - 80 - (knobSize + 10) * 4; // 4 macro knobs
    int32_t startY = config.height - 120;
    
    for (int i = 0; i < 4; ++i) {
        int paramID = kParamMass + i;
        if (knobControls[paramID]) {
            knobControls[paramID]->setViewSize(VSTGUI::CRect(
                startX + i * (knobSize + 10), startY,
                startX + i * (knobSize + 10) + knobSize, startY + knobSize
            ));
        }
    }
    
    // Master gain knob
    if (knobControls[kParamMasterGain]) {
        knobControls[kParamMasterGain]->setViewSize(VSTGUI::CRect(
            config.width - 150, 60, config.width - 50, 160
        ));
    }
    
    // Update current screen visibility
    for (int i = 0; i < kNumScreens; ++i) {
        if (screens[i]) {
            screens[i]->setViewSize(size);
            screens[i]->setMouseableArea(size);
        }
    }
    
    if (frame) frame->invalid();
}

bool PeriodicInstrumentsEditor::handleGlobalKeyDown(VSTGUI::VstKeyCode& keyCode) {
    // Ctrl/Cmd + 1-4 for screen switching
    if (keyCode.modifier & VSTGUI::MODIFIER_CONTROL) {
        if (keyCode.virt >= VSTGUI::VKEY_1 && keyCode.virt <= VSTGUI::VKEY_4) {
            int screenIndex = keyCode.virt - VSTGUI::VKEY_1;
            showScreen(static_cast<ScreenID>(screenIndex));
            return true;
        }
        // Ctrl+1-7 for period jumping (when on periodic table)
        if (currentScreen == kScreenPeriodicTable && keyCode.virt >= VSTGUI::VKEY_1 && keyCode.virt <= VSTGUI::VKEY_7) {
            if (periodicTableView) {
                return periodicTableView->jumpToPeriod(keyCode.virt - VSTGUI::VKEY_1 + 1);
            }
        }
    }
    
    // Escape to go back to periodic table
    if (keyCode.virt == VSTGUI::VKEY_ESCAPE && currentScreen != kScreenPeriodicTable) {
        showScreen(kScreenPeriodicTable);
        return true;
    }
    
    // Tab navigation
    if (keyCode.virt == VSTGUI::VKEY_TAB) {
        updateFocusChain();
        return true;
    }
    
    return false;
}

bool PeriodicInstrumentsEditor::handlePeriodicTableKeyDown(VSTGUI::VstKeyCode& keyCode) {
    if (periodicTableView) {
        return periodicTableView->onKeyDown(keyCode);
    }
    return false;
}

void PeriodicInstrumentsEditor::updateFocusChain() {
    // Build focus chain: periodic table -> knobs -> nav bar
    std::vector<VSTGUI::CControl*> focusChain;
    
    if (currentScreen == kScreenPeriodicTable && periodicTableView) {
        focusChain.push_back(periodicTableView.get());
    }
    
    // Add knobs in order
    for (int i = 1; i < kNumParameters; ++i) {
        if (knobControls[i]) {
            focusChain.push_back(knobControls[i].get());
        }
    }
    if (knobControls[kParamMasterGain]) {
        focusChain.push_back(knobControls[kParamMasterGain].get());
    }
    
    // Add nav buttons
    for (int i = 0; i < kNumScreens; ++i) {
        if (navButtons[i]) {
            focusChain.push_back(navButtons[i].get());
        }
    }
    
    // Set focus to next in chain
    if (!focusChain.empty()) {
        auto it = std::find(focusChain.begin(), focusChain.end(), focusedControl);
        if (it != focusChain.end()) {
            ++it;
            if (it == focusChain.end()) it = focusChain.begin();
            focusedControl = *it;
        } else {
            focusedControl = focusChain[0];
        }
        
        if (focusedControl) {
            focusedControl->takeFocus();
        }
    }
}

} // namespace PeriodicInstruments