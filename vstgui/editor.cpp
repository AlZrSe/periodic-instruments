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
#include <vstguiinit.h>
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
#include <cdrawdefs.h>
#include <platform/iplatformframe.h>
#include <platform/win32/win32frame.h>
#include <platform/linux/x11frame.h>

#ifdef _WIN32
#include <windows.h>
#endif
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
}

int32_t EditorViewContainer::onKeyDown(::VstKeyCode& keyCode) {
    if (editor) {
        return editor->onKeyDown(keyCode) ? 1 : 0;
    }
    return 0;
}

int32_t EditorViewContainer::onKeyUp(::VstKeyCode& keyCode) {
    if (editor) {
        return editor->onKeyUp(keyCode) ? 1 : 0;
    }
    return 0;
}

// Static instance for C interface
static std::unordered_map<size_t, PeriodicInstrumentsEditor*> gEditorHandles;
static size_t gNextHandle = 1;

// Trace helper for diagnosing crashes (writes to stderr, flushed immediately)
static void editorTrace(const char* msg) {
    fprintf(stderr, "[vstgui-editor] %s\n", msg);
    fflush(stderr);
}

// C interface implementation
extern "C" {

static bool gVSTGUIInitialized = false;

size_t periodic_instruments_editor_create(void* parentWindow, int32_t width, int32_t height, double scaleFactor) {
    editorTrace("create: begin");
    
    // Initialize VSTGUI on first editor creation
    if (!gVSTGUIInitialized) {
        #ifdef _WIN32
        HINSTANCE hInstance = GetModuleHandle(nullptr);
        VSTGUI::init(hInstance);
        #else
        VSTGUI::init(nullptr);
        #endif
        gVSTGUIInitialized = true;
        editorTrace("create: VSTGUI initialized");
    }
    
    EditorConfig config;
    config.width = width;
    config.height = height;
    config.scaleFactor = scaleFactor;
    
    auto* editor = PeriodicInstrumentsEditor::create(parentWindow, config);
    editorTrace("create: editor built");
    if (!editor) {
        return 0;
    }
    
    size_t handle = gNextHandle++;
    gEditorHandles[handle] = editor;
    editorTrace("create: done");
    return handle;
}

void periodic_instruments_editor_destroy(size_t handle) {
    editorTrace("destroy: begin");
    auto it = gEditorHandles.find(handle);
    if (it != gEditorHandles.end()) {
        delete it->second;
        gEditorHandles.erase(it);
        editorTrace("destroy: deleted editor");
    } else {
        editorTrace("destroy: handle not found!");
    }
    
    // Exit VSTGUI when last editor is destroyed
    if (gEditorHandles.empty() && gVSTGUIInitialized) {
        VSTGUI::exit();
        gVSTGUIInitialized = false;
        editorTrace("destroy: VSTGUI exited");
    }
    editorTrace("destroy: end");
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
    // VSTGUI must be initialized once before any view is created
    // (initializes the platform factory and default fonts like kNormalFont)
    static bool vstguiInitialized = false;
    if (!vstguiInitialized) {
        editorTrace("create: initializing VSTGUI");
#if defined(_WIN32)
        VSTGUI::init(GetModuleHandle(nullptr));
#else
        VSTGUI::init(nullptr);
#endif
        vstguiInitialized = true;
        editorTrace("create: VSTGUI initialized");
    }
    
    editorTrace("create: constructing editor");
    auto* editor = new PeriodicInstrumentsEditor(config);
    editorTrace("create: constructor done, opening frame");
    if (!editor->open(parentWindow, nullptr)) {
        delete editor;
        return nullptr;
    }
    editorTrace("create: frame open done");
    return editor;
}

PeriodicInstrumentsEditor::PeriodicInstrumentsEditor(const EditorConfig& config)
    : config(config)
    , frame(nullptr)
    , rootView(nullptr) {
    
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
    
    // Close the frame first: CFrame::close() calls forget() itself and destroys the
    // frame, which releases its reference to the root view and all child views.
    if (frame) {
        frame->close();
        frame = nullptr;
    }
    
    // Frame has destroyed all child views. Our unique_ptrs still hold pointers to
    // those views, but calling reset() would call forget() on already-destroyed objects.
    // Use release() to avoid calling the deleter (forget()).
    periodicTableView.release();
    elementDetailView.release();
    presetBrowserView.release();
    settingsView.release();
    
    for (auto& knob : knobControls) {
        knob.release();
    }
    
    for (auto& screen : screens) {
        screen.release();
    }
    
    navBar.release();
    rootView.release();
}

bool PeriodicInstrumentsEditor::open(void* parent, VSTGUI::IPlatformFrameCallback* callback) {
    editorTrace("open: creating CFrame");
    // Create CFrame with editor interface
    frame = new VSTGUI::CFrame(VSTGUI::CRect(0, 0, config.width, config.height), this);
    
    if (!frame) {
        return false;
    }
    
    // Add root view to frame (remember() keeps our own reference; the frame owns one too)
    if (rootView) {
        editorTrace("open: adding root view");
        rootView->remember();
        frame->addView(rootView.get());
    }
    
    // Set background color
    frame->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF)); // Dark background
    
    // Open the frame
    editorTrace("open: calling frame->open");
    bool result = frame->open(parent, VSTGUI::PlatformType::kDefaultNative, nullptr);
    editorTrace("open: frame->open returned");
    
    if (result) {
        // Set initial size
        frame->setSize(config.width, config.height);
        
        // Apply scale factor (zoom)
        if (config.scaleFactor != 1.0) {
            frame->setZoom(config.scaleFactor);
        }
        
        // Initial parameter sync
        std::array<float, kNumParameters> values;
        for (int i = 0; i < kNumParameters; ++i) {
            values[i] = get_parameter_value(i);
        }
        setAllParameterValues(values);
        
        // Re-layout the table view after frame is fully opened and sized
        layoutPeriodicTableScreen();
    }
    
    return result;
}

void PeriodicInstrumentsEditor::close() {
    if (frame) {
        // CFrame::close() already calls forget() and destroys the frame
        frame->close();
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

int32_t PeriodicInstrumentsEditor::onKeyDown(::VstKeyCode& keyCode) {
    // Try global shortcuts first
    if (handleGlobalKeyDown(keyCode)) {
        return 1;
    }
    
    // Try screen-specific handling
    if (currentScreen == kScreenPeriodicTable) {
        if (handlePeriodicTableKeyDown(keyCode)) {
            return 1;
        }
    }
    
    // Default handling
    return 0;
}

int32_t PeriodicInstrumentsEditor::onKeyUp(::VstKeyCode& keyCode) {
    return 0;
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

// VSTGUIEditorInterface implementation
void PeriodicInstrumentsEditor::doIdleStuff() {
    // Called periodically for idle processing
}

int32_t PeriodicInstrumentsEditor::getKnobMode() const {
    return -1; // Use host default
}

bool PeriodicInstrumentsEditor::beforeSizeChange(const VSTGUI::CRect& newSize, const VSTGUI::CRect& oldSize) {
    // Allow size changes
    return true;
}

VSTGUI::CFrame* PeriodicInstrumentsEditor::getFrame() const {
    return frame;
}

void PeriodicInstrumentsEditor::setFrame(VSTGUI::CFrame* f) {
    frame = f;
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
    highlightTimer = VSTGUIUniquePtr<VSTGUI::CVSTGUITimer>(new VSTGUI::CVSTGUITimer([this](VSTGUI::CVSTGUITimer* timer) {
        highlightActive = false;
        timer->stop();
        // Note: do NOT call forget() here - highlightTimer owns the reference
        if (frame) frame->invalid();
    }, 150, true)); // 150ms highlight
    
    if (frame) frame->invalid();
}

void PeriodicInstrumentsEditor::setScaleFactor(double factor) {
    config.scaleFactor = factor;
    if (frame) {
        frame->setZoom(factor);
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
    editorTrace("initUI: root view");
    rootView = VSTGUIUniquePtr<EditorViewContainer>(new EditorViewContainer(VSTGUI::CRect(0, 0, config.width, config.height), this));
    rootView->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    rootView->setMouseEnabled(true);
    rootView->setMouseableArea(VSTGUI::CRect(0, 0, config.width, config.height));
    
    // Create all screens
    editorTrace("initUI: periodic table screen");
    createPeriodicTableScreen();
    editorTrace("initUI: element detail screen");
    createElementDetailScreen();
    editorTrace("initUI: preset browser screen");
    createPresetBrowserScreen();
    editorTrace("initUI: settings screen");
    createSettingsScreen();
    
    // Create navigation bar
    editorTrace("initUI: nav bar");
    createNavBar();
    
    // Create macro knobs
    editorTrace("initUI: macro knobs");
    createMacroKnobs();
    
    // Show default screen
    editorTrace("initUI: showScreen");
    showScreen(kScreenPeriodicTable);
    
    // Initial layout
    editorTrace("initUI: layout");
    VSTGUI::CRect size(0, 0, config.width, config.height);
    updateLayoutForSize(size);
    editorTrace("initUI: done");
}

void PeriodicInstrumentsEditor::createPeriodicTableScreen() {
    auto container = VSTGUIUniquePtr<VSTGUI::CViewContainer>(new VSTGUI::CViewContainer(getViewSize()));
    editorTrace("pt: container created");
    container->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    
    // Create periodic table view - placeholder size, will be laid out in layoutPeriodicTableScreen
    VSTGUI::CRect initialTableRect(0, 0, 100, 100);
    fprintf(stderr, "[editor] creating PeriodicTableView with rect=(%.0f,%.0f,%.0f,%.0f)\n", 
            initialTableRect.left, initialTableRect.top, initialTableRect.right, initialTableRect.bottom);
    fflush(stderr);
    periodicTableView = VSTGUIUniquePtr<PeriodicTableView>(new PeriodicTableView(initialTableRect));
    editorTrace("pt: periodicTableView constructed");
    periodicTableView->setListener(this);
    editorTrace("pt: listener set");
    periodicTableView->setSelectedElement(selectedElement);
    editorTrace("pt: selected element set");
    periodicTableView->remember();
    container->addView(periodicTableView.get());
    editorTrace("pt: table added to container");
    
    // Add title - centered at top
    editorTrace("pt: creating title");
    int32_t containerWidth = static_cast<int32_t>(getViewSize().getWidth());
    int32_t titleWidth = 400;
    int32_t titleX = (containerWidth - titleWidth) / 2;
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(titleX, 10, titleX + titleWidth, 40), VSTGUI::UTF8String("Periodic Instruments"));
    title->setFont(VSTGUI::kNormalFontVeryBig);
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setHoriAlign(VSTGUI::CHoriTxtAlign::kCenterText);
    container->addView(title);
    editorTrace("pt: title added");
    
    // Add element info label below title - centered
    VSTGUI::UTF8String infoText = "Select an element";
    int32_t infoWidth = 300;
    int32_t infoX = (containerWidth - infoWidth) / 2;
    auto infoLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(infoX, 50, infoX + infoWidth, 75), VSTGUI::UTF8String(infoText));
    infoLabel->setFontColor(VSTGUI::CColor(0xC8, 0xC8, 0xD2, 0xFF));
    infoLabel->setFont(VSTGUI::kNormalFont);
    infoLabel->setHoriAlign(VSTGUI::CHoriTxtAlign::kCenterText);
    infoLabel->setTag(1000); // Tag for updates
    container->addView(infoLabel);
    editorTrace("pt: info label added");
    
    screens[kScreenPeriodicTable] = std::move(container);
    editorTrace("pt: container stored");
    if (rootView) {
        screens[kScreenPeriodicTable]->remember();
        rootView->addView(screens[kScreenPeriodicTable].get());
    }
    editorTrace("pt: container added to root");
    
    // Layout the table immediately so it has correct size before first draw
    layoutPeriodicTableScreen();
}

void PeriodicInstrumentsEditor::createElementDetailScreen() {
    auto container = VSTGUIUniquePtr<VSTGUI::CViewContainer>(new VSTGUI::CViewContainer(getViewSize()));
    container->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    
    elementDetailView = VSTGUIUniquePtr<ElementDetailView>(new ElementDetailView(VSTGUI::CRect(20, 60, 1160, 720)));
    elementDetailView->setListener(this);
    elementDetailView->remember();
    container->addView(elementDetailView.get());
    
    // Back button
    auto backButton = new VSTGUI::CTextButton(VSTGUI::CRect(20, 10, 100, 40), this, 2000, VSTGUI::UTF8String("Back"), VSTGUI::CTextButton::kKickStyle);
    backButton->setFont(VSTGUI::kNormalFont);
    container->addView(backButton);
    
    // Title
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(130, 10, 500, 40), VSTGUI::UTF8String("Element Detail"));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setFont(VSTGUI::kNormalFontVeryBig);
    container->addView(title);
    
    screens[kScreenElementDetail] = std::move(container);
    if (rootView) {
        screens[kScreenElementDetail]->remember();
        rootView->addView(screens[kScreenElementDetail].get());
    }
    screens[kScreenElementDetail]->setVisible(false);
}

void PeriodicInstrumentsEditor::createPresetBrowserScreen() {
    auto container = VSTGUIUniquePtr<VSTGUI::CViewContainer>(new VSTGUI::CViewContainer(getViewSize()));
    container->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    
    presetBrowserView = VSTGUIUniquePtr<PresetBrowserView>(new PresetBrowserView(VSTGUI::CRect(20, 60, 1160, 720)));
    presetBrowserView->remember();
    container->addView(presetBrowserView.get());
    
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 10, 500, 40), VSTGUI::UTF8String("Preset Browser"));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setFont(VSTGUI::kNormalFontVeryBig);
    container->addView(title);
    
    screens[kScreenPresetBrowser] = std::move(container);
    if (rootView) {
        screens[kScreenPresetBrowser]->remember();
        rootView->addView(screens[kScreenPresetBrowser].get());
    }
    screens[kScreenPresetBrowser]->setVisible(false);
}

void PeriodicInstrumentsEditor::createSettingsScreen() {
    auto container = VSTGUIUniquePtr<VSTGUI::CViewContainer>(new VSTGUI::CViewContainer(getViewSize()));
    container->setBackgroundColor(VSTGUI::CColor(0x12, 0x12, 0x16, 0xFF));
    
    settingsView = VSTGUIUniquePtr<SettingsView>(new SettingsView(VSTGUI::CRect(20, 60, 1160, 720)));
    settingsView->remember();
    container->addView(settingsView.get());
    
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 10, 500, 40), VSTGUI::UTF8String("Settings"));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setFont(VSTGUI::kNormalFontVeryBig);
    container->addView(title);
    
    screens[kScreenSettings] = std::move(container);
    if (rootView) {
        screens[kScreenSettings]->remember();
        rootView->addView(screens[kScreenSettings].get());
    }
    screens[kScreenSettings]->setVisible(false);
}

void PeriodicInstrumentsEditor::createNavBar() {
    navBar = VSTGUIUniquePtr<VSTGUI::CViewContainer>(new VSTGUI::CViewContainer(VSTGUI::CRect(0, config.height - 50, config.width, config.height)));
    navBar->setBackgroundColor(VSTGUI::CColor(0x0E, 0x0E, 0x12, 0xFF));
    
    const char* screenNames[kNumScreens] = {"Table", "Detail", "Presets", "Settings"};
    int32_t buttonWidth = config.width / kNumScreens;
    
    for (int i = 0; i < kNumScreens; ++i) {
        auto button = new VSTGUI::CTextButton(
            VSTGUI::CRect(i * buttonWidth, 0, (i + 1) * buttonWidth, 50),
            this, 3000 + i,
            VSTGUI::UTF8String(screenNames[i]),
            VSTGUI::CTextButton::kKickStyle
        );
        button->setFont(VSTGUI::kNormalFontSmall);
        navButtons[i] = VSTGUIUniquePtr<VSTGUI::CControl>(button);
        button->remember();
        navBar->addView(button);
    }
    
    // Set first button as selected
    navButtons[0]->setValue(1.0f);
    
    if (rootView) {
        navBar->remember();
        rootView->addView(navBar.get());
    }
}

void PeriodicInstrumentsEditor::createMacroKnobs() {
    // Knob names for parameters 2,3,4,5 (Mass, Reactivity, State, Radiance)
    const char* macroKnobNames[4] = {"Mass", "Reactivity", "State", "Radiance"};
    int32_t knobSize = 64;
    int32_t knobGap = 10;
    int32_t rightMargin = 20;
    int32_t knobAreaWidth = 140;
    int32_t startX = config.width - rightMargin - knobAreaWidth;
    
    // Master Gain (Parameter 0) - larger, positioned at top right
    // Use square rect (100x100) to render as circle, not ellipse
    int32_t gainKnobSize = 100;
    auto gainKnob = VSTGUIUniquePtr<KnobControl>(new KnobControl(
        VSTGUI::CRect(config.width - rightMargin - gainKnobSize, 100, 
                      config.width - rightMargin, 100 + gainKnobSize),
        this, kParamMasterGain, "Gain"
    ));
    gainKnob->setValueNormalized(0.5f);
    gainKnob->setShowValue(true);
    gainKnob->setValueFormat(KnobControl::ValueFormat::dB);
    knobControls[kParamMasterGain] = std::move(gainKnob);
    if (rootView) {
        knobControls[kParamMasterGain]->remember();
        rootView->addView(knobControls[kParamMasterGain].get());
    }
    
    // Create macro knobs (parameters 2-5) - stacked vertically on the right, BELOW gain knob
    int32_t startY = 220; // Below gain knob (ends at y=200) + 20px gap
    
    for (int i = 0; i < 4; ++i) {
        int paramID = kParamMass + i; // 2, 3, 4, 5
        auto knob = VSTGUIUniquePtr<KnobControl>(new KnobControl(
            VSTGUI::CRect(startX + (knobAreaWidth - knobSize) / 2, startY + i * (knobSize + knobGap),
                         startX + (knobAreaWidth - knobSize) / 2 + knobSize, startY + i * (knobSize + knobGap) + knobSize),
            this, paramID, macroKnobNames[i]
        ));
        knob->setValueNormalized(0.5f); // Default value
        knob->setShowValue(true);
        knob->setValueFormat(KnobControl::ValueFormat::Linear);
        knobControls[paramID] = std::move(knob);
        if (rootView) {
            knobControls[paramID]->remember();
            rootView->addView(knobControls[paramID].get());
        }
    }
}

void PeriodicInstrumentsEditor::layoutPeriodicTableScreen() {
    editorTrace("pt: layoutPeriodicTableScreen called");
    if (!screens[kScreenPeriodicTable]) {
        editorTrace("pt: no screen");
        return;
    }
    editorTrace("pt: has screen");
    if (!periodicTableView) {
        editorTrace("pt: no table view");
        return;
    }
    editorTrace("pt: has table view");
    
    VSTGUI::CRect bounds = getViewSize();
    int32_t margin = 20;
    int32_t navBarHeight = 50;
    
    // Title area: 10-45 (title) + 50-75 (info label) = 80px header
    // Add extra padding to avoid visual overlap with period 1 (H/He)
    // Increase headerHeight to move table further down below title + info label
    int32_t headerHeight = 160;
    
    // Update periodic table view size - use most of the space, leave 140px on right for knobs
    if (periodicTableView) {
        VSTGUI::CRect tableRect(margin, headerHeight, 
                               bounds.right - margin - 140,
                               bounds.bottom - navBarHeight - margin);
        editorTrace("pt: tableRect set");
        periodicTableView.get()->setViewSize(tableRect);
        VSTGUI::CRect checkRect = periodicTableView.get()->getViewSize();
        char buf[128];
        sprintf(buf, "pt: after setViewSize check=%.0f,%.0f,%.0f,%.0f", checkRect.left, checkRect.top, checkRect.right, checkRect.bottom);
        editorTrace(buf);
        // setMouseableArea expects LOCAL coordinates (view's own coordinate system)
        VSTGUI::CRect localRect(0, 0, tableRect.getWidth(), tableRect.getHeight());
        periodicTableView.get()->setMouseableArea(localRect);
        periodicTableView.get()->invalid(); // Force redraw
    }
}

void PeriodicInstrumentsEditor::layoutElementDetailScreen() {
    if (!screens[kScreenElementDetail]) return;
    
    VSTGUI::CRect bounds = getViewSize();
    int32_t margin = 20;
    int32_t navBarHeight = 50;
    
    if (elementDetailView) {
        VSTGUI::CRect detailRect(margin, 60, bounds.right - margin, bounds.bottom - navBarHeight - margin);
        elementDetailView.get()->setViewSize(detailRect);
        VSTGUI::CRect localRect(0, 0, detailRect.getWidth(), detailRect.getHeight());
        elementDetailView.get()->setMouseableArea(localRect);
    }
}

void PeriodicInstrumentsEditor::layoutPresetBrowserScreen() {
    if (!screens[kScreenPresetBrowser]) return;
    
    VSTGUI::CRect bounds = getViewSize();
    int32_t margin = 20;
    int32_t navBarHeight = 50;
    
    if (presetBrowserView) {
        VSTGUI::CRect browserRect(margin, 60, bounds.right - margin, bounds.bottom - navBarHeight - margin);
        presetBrowserView.get()->setViewSize(browserRect);
        VSTGUI::CRect localRect(0, 0, browserRect.getWidth(), browserRect.getHeight());
        presetBrowserView.get()->setMouseableArea(localRect);
    }
}

void PeriodicInstrumentsEditor::layoutSettingsScreen() {
    if (!screens[kScreenSettings]) return;
    
    VSTGUI::CRect bounds = getViewSize();
    int32_t margin = 20;
    int32_t navBarHeight = 50;
    
    if (settingsView) {
        VSTGUI::CRect settingsRect(margin, 60, bounds.right - margin, bounds.bottom - navBarHeight - margin);
        settingsView.get()->setViewSize(settingsRect);
        VSTGUI::CRect localRect(0, 0, settingsRect.getWidth(), settingsRect.getHeight());
        settingsView.get()->setMouseableArea(localRect);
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
        navBar.get()->setViewSize(VSTGUI::CRect(0, config.height - 50, config.width, config.height));
        int32_t buttonWidth = config.width / kNumScreens;
        for (int i = 0; i < kNumScreens; ++i) {
            if (navButtons[i]) {
                navButtons[i].get()->setViewSize(VSTGUI::CRect(i * buttonWidth, 0, (i + 1) * buttonWidth, 50));
            }
        }
    }
    
    // Update knob positions
    int32_t knobSize = 64;
    int32_t knobGap = 10;
    int32_t rightMargin = 20;
    int32_t knobAreaWidth = 140;
    int32_t startX = config.width - rightMargin - knobAreaWidth;
    
    // Master gain knob - top right
    if (knobControls[kParamMasterGain]) {
        knobControls[kParamMasterGain].get()->setViewSize(VSTGUI::CRect(
            config.width - 150, 100, config.width - 30, 200
        ));
    }
    
    // Macro knobs (parameters 2-5) - stacked vertically below gain knob
    int32_t startY = 220; // Below gain knob (ends at y=200) + 20px gap
    
    for (int i = 0; i < 4; ++i) {
        int paramID = kParamMass + i;
        if (knobControls[paramID]) {
            knobControls[paramID].get()->setViewSize(VSTGUI::CRect(
                startX + (knobAreaWidth - knobSize) / 2, startY + i * (knobSize + knobGap),
                startX + (knobAreaWidth - knobSize) / 2 + knobSize, startY + i * (knobSize + knobGap) + knobSize
            ));
        }
    }
    
    // Update current screen visibility
    for (int i = 0; i < kNumScreens; ++i) {
        if (screens[i]) {
            screens[i].get()->setMouseableArea(size);
        }
    }
    
    if (frame) frame->invalid();
}

bool PeriodicInstrumentsEditor::handleGlobalKeyDown(::VstKeyCode& keyCode) {
    // Ctrl/Cmd + F1-F4 for screen switching
    if (keyCode.modifier & MODIFIER_CONTROL) {
        if (keyCode.virt >= VKEY_F1 && keyCode.virt <= VKEY_F4) {
            int screenIndex = keyCode.virt - VKEY_F1;
            showScreen(static_cast<ScreenID>(screenIndex));
            return true;
        }
        // Ctrl+F1-F7 for period jumping (when on periodic table)
        if (currentScreen == kScreenPeriodicTable && keyCode.virt >= VKEY_F1 && keyCode.virt <= VKEY_F7) {
            if (periodicTableView) {
                return periodicTableView.get()->jumpToPeriod(keyCode.virt - VKEY_F1 + 1);
            }
        }
    }
    
    // Escape to go back to periodic table
    if (keyCode.virt == VKEY_ESCAPE && currentScreen != kScreenPeriodicTable) {
        showScreen(kScreenPeriodicTable);
        return true;
    }
    
    // Tab navigation
    if (keyCode.virt == VKEY_TAB) {
        updateFocusChain();
        return true;
    }
    
    return false;
}

bool PeriodicInstrumentsEditor::handlePeriodicTableKeyDown(::VstKeyCode& keyCode) {
    if (periodicTableView) {
        return periodicTableView.get()->onKeyDown(keyCode);
    }
    return false;
}

void PeriodicInstrumentsEditor::updateFocusChain() {
    // Build focus chain: knobs -> nav bar (PeriodicTableView is a CView, not CControl)
    std::vector<VSTGUI::CControl*> focusChain;
    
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

} // namespace PeriodicInstruments 
  
  
  
  
  
  
 