//
// Settings View Implementation - Global plugin settings
//

#include "settings_view.h"

namespace PeriodicInstruments {

SettingsView::SettingsView(const VSTGUI::CRect& size)
    : VSTGUI::CViewContainer(size)
    , backgroundColor(0x12, 0x12, 0x16, 0xFF)
    , textColor(0xF0, 0xF0, 0xF0, 0xFF)
    , secondaryTextColor(0xB4, 0xB4, 0xBE, 0xFF)
    , accentColor(0x00, 0x7A, 0xCC, 0xFF) {
    
    setBackgroundColor(backgroundColor);
    setMouseEnabled(true);
    setMouseableArea(size);
    
    createSettingsUI();
}

SettingsView::~SettingsView() = default;

void SettingsView::draw(VSTGUI::CDrawContext* context) {
    VSTGUI::CViewContainer::draw(context);
    
    // Draw background
    VSTGUI::CRect viewRect = getViewSize();
    context->setFillColor(backgroundColor);
    context->drawRect(viewRect, VSTGUI::kDrawFilled);
}

void SettingsView::createSettingsUI() {
    VSTGUI::CRect viewSize = getViewSize();
    int32_t margin = 20;
    int32_t lineHeight = 28;
    int32_t currentY = margin;
    int32_t labelWidth = viewSize.getWidth() - 2 * margin;
    
    // Fonts
    VSTGUI::CFontRef titleFont = VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 16, VSTGUI::kBoldFace));
    VSTGUI::CFontRef labelFont = VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 14));
    VSTGUI::CFontRef smallFont = VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 12));
    
    // Title
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 20, 400, 50), VSTGUI::UTF8String("Settings"));
    title->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 24, VSTGUI::kBoldFace)));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setTransparent(true);
    addView(title);
    
    int32_t currentY = 60;
    
    // MIDI Learn section
    auto midiLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 400, currentY + 30), VSTGUI::UTF8String("MIDI Learn"));
    midiLabel->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 16, VSTGUI::kBoldFace)));
    midiLabel->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    midiLabel->setTransparent(true);
    addView(midiLabel);
    currentY += 35;
    
    auto midiStatus = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 600, currentY + 25), VSTGUI::UTF8String("Right-click any parameter in DAW → Learn MIDI CC"));
    midiStatus->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 12)));
    midiStatus->setFontColor(VSTGUI::CColor(0xB4, 0xB4, 0xBE, 0xFF));
    midiStatus->setTransparent(true);
    addView(midiStatus);
    currentY += 30;
    
    // MPE section
    auto mpeLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 400, currentY + 30), VSTGUI::UTF8String("MPE (MIDI Polyphonic Expression)"));
    mpeLabel->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 16, VSTGUI::kBoldFace)));
    mpeLabel->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    mpeLabel->setTransparent(true);
    addView(mpeLabel);
    currentY += 35;
    
    auto mpeStatus = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 600, currentY + 25), VSTGUI::UTF8String("MPE support: Enabled (per-voice pitch bend, pressure, timbre)"));
    mpeStatus->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 12)));
    mpeStatus->setFontColor(VSTGUI::CColor(0xB4, 0xB4, 0xBE, 0xFF));
    mpeStatus->setTransparent(true);
    addView(mpeStatus);
    currentY += 40;
    
    // UI Scaling section
    auto uiLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 400, currentY + 30), VSTGUI::UTF8String("UI Scaling"));
    uiLabel->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 16, VSTGUI::kBoldFace)));
    uiLabel->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    uiLabel->setTransparent(true);
    addView(uiLabel);
    currentY += 35;
    
    auto uiStatus = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 600, currentY + 25), VSTGUI::UTF8String("UI Scale: 100% (follows host/OS DPI)"));
    uiStatus->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 12)));
    uiStatus->setFontColor(VSTGUI::CColor(0xB4, 0xB4, 0xBE, 0xFF));
    uiStatus->setTransparent(true);
    addView(uiStatus);
    currentY += 40;
    
    // Theme section
    auto themeLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 400, currentY + 30), VSTGUI::UTF8String("Theme"));
    themeLabel->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 16, VSTGUI::kBoldFace)));
    themeLabel->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    themeLabel->setTransparent(true);
    addView(themeLabel);
    currentY += 35;
    
    auto themeStatus = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 600, currentY + 25), VSTGUI::UTF8String("Dark (default) - follows host theme"));
    themeStatus->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 12)));
    themeStatus->setFontColor(VSTGUI::CColor(0xB4, 0xB4, 0xBE, 0xFF));
    themeStatus->setTransparent(true);
    addView(themeStatus);
    currentY += 40;
    
    // Audio Settings section
    auto audioLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 400, currentY + 30), VSTGUI::UTF8String("Audio Settings"));
    audioLabel->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 16, VSTGUI::kBoldFace)));
    audioLabel->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    audioLabel->setTransparent(true);
    addView(audioLabel);
    currentY += 35;
    
    auto audioStatus = new VSTGUI::CTextLabel(VSTGUI::CRect(20, currentY, 600, currentY + 25), VSTGUI::UTF8String("Sample Rate: Host-defined  |  Buffer Size: Host-defined"));
    audioStatus->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 12)));
    audioStatus->setFontColor(VSTGUI::CColor(0xB4, 0xB4, 0xBE, 0xFF));
    audioStatus->setTransparent(true);
    addView(audioStatus);
}

} // namespace PeriodicInstruments