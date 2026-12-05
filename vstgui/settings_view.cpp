//
// Settings View Implementation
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

void SettingsView::createSettingsUI() {
    int32_t y = 20;
    int32_t lineHeight = 35;
    int32_t leftCol = 20;
    int32_t rightCol = 350;
    int32_t controlWidth = 250;
    
    // Title
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 580, y + 40), "Settings");
    title->setFontColor(textColor);
    title->setFont(VSTGUI::CFontDesc("Arial", 20, VSTGUI::kBoldFace));
    title->setTransparent(true);
    addView(title);
    y += 50;
    
    // MIDI Learn Section
    auto midiTitle = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 580, y + 25), "MIDI Learn");
    midiTitle->setFontColor(accentColor);
    midiTitle->setFont(VSTGUI::CFontDesc("Arial", 14, VSTGUI::kBoldFace));
    midiTitle->setTransparent(true);
    addView(midiTitle);
    y += 30;
    
    auto midiStatus = new VSTGUI::CTextLabel(
        VSTGUI::CRect(leftCol, y, 580, y + 20),
        "Status: Ready (Right-click parameter in DAW → Learn MIDI CC)"
    );
    midiStatus->setFontColor(secondaryTextColor);
    midiStatus->setFont(VSTGUI::CFontDesc("Arial", 11));
    midiStatus->setTransparent(true);
    addView(midiStatus);
    y += 25;
    
    auto clearMidiButton = new VSTGUI::CButton(VSTGUI::CRect(leftCol, y, leftCol + 180, y + 30), nullptr, 2001);
    clearMidiButton->setTitle("Clear All MIDI Mappings");
    clearMidiButton->setFont(VSTGUI::CFontDesc("Arial", 11));
    addView(clearMidiButton);
    y += 45;
    
    // MPE Section
    auto mpeTitle = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 580, y + 25), "MPE (MIDI Polyphonic Expression)");
    mpeTitle->setFontColor(accentColor);
    mpeTitle->setFont(VSTGUI::CFontDesc("Arial", 14, VSTGUI::kBoldFace));
    mpeTitle->setTransparent(true);
    addView(mpeTitle);
    y += 30;
    
    auto mpeEnabled = new VSTGUI::CButton(VSTGUI::CRect(leftCol, y, leftCol + 120, y + 30), nullptr, 2002);
    mpeEnabled->setTitle("Enable MPE");
    mpeEnabled->setFont(VSTGUI::CFontDesc("Arial", 11));
    mpeEnabled->setStyle(VSTGUI::CButton::kRoundRect);
    addView(mpeEnabled);
    y += 40;
    
    auto mpeInfo = new VSTGUI::CTextLabel(
        VSTGUI::CRect(leftCol, y, 580, y + 40),
        "MPE allows per-note pitch bend, timbre, and pressure control.\nRequires MPE-compatible controller (e.g., ROLI Seaboard, LinnStrument)."
    );
    mpeInfo->setFontColor(secondaryTextColor);
    mpeInfo->setFont(VSTGUI::CFontDesc("Arial", 11));
    mpeInfo->setTransparent(true);
    mpeInfo->setStyle(VSTGUI::CTextLabel::kMultiLine);
    addView(mpeInfo);
    y += 50;
    
    // UI Scaling Section
    auto uiTitle = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 580, y + 25), "UI Scaling");
    uiTitle->setFontColor(accentColor);
    uiTitle->setFont(VSTGUI::CFontDesc("Arial", 14, VSTGUI::kBoldFace));
    uiTitle->setTransparent(true);
    addView(uiTitle);
    y += 30;
    
    auto scaleLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, rightCol, y + 20), "Scale Factor:");
    scaleLabel->setFontColor(textColor);
    scaleLabel->setFont(VSTGUI::CFontDesc("Arial", 12));
    scaleLabel->setTransparent(true);
    addView(scaleLabel);
    
    // Scale knob (using CAnimKnob as placeholder)
    auto scaleKnob = new VSTGUI::CAnimKnob(VSTGUI::CRect(rightCol, y, rightCol + 60, y + 60), nullptr, 2003, nullptr);
    scaleKnob->setMin(1.0);  // 100%
    scaleKnob->setMax(2.0);  // 200%
    scaleKnob->setValue(1.0);
    addView(scaleKnob);
    
    auto scaleValue = new VSTGUI::CTextLabel(VSTGUI::CRect(rightCol + 70, y + 20, rightCol + 150, y + 40), "100%");
    scaleValue->setFontColor(textColor);
    scaleValue->setFont(VSTGUI::CFontDesc("Arial", 12));
    scaleValue->setTransparent(true);
    addView(scaleValue);
    y += 70;
    
    // Theme Section
    auto themeTitle = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 580, y + 25), "Theme");
    themeTitle->setFontColor(accentColor);
    themeTitle->setFont(VSTGUI::CFontDesc("Arial", 14, VSTGUI::kBoldFace));
    themeTitle->setTransparent(true);
    addView(themeTitle);
    y += 30;
    
    auto themeLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, rightCol, y + 20), "Color Theme:");
    themeLabel->setFontColor(textColor);
    themeLabel->setFont(VSTGUI::CFontDesc("Arial", 12));
    themeLabel->setTransparent(true);
    addView(themeLabel);
    
    auto themeCombo = new VSTGUI::CComboBox(VSTGUI::CRect(rightCol, y, rightCol + 200, y + 20), nullptr, 2004);
    themeCombo->setFont(VSTGUI::CFontDesc("Arial", 11));
    themeCombo->setFrameColor(VSTGUI::CColor(0x2A, 0x2A, 0x2E, 0xFF));
    themeCombo->setBackColor(VSTGUI::CColor(0x1A, 0x1A, 0x1E, 0xFF));
    themeCombo->setFontColor(textColor);
    themeCombo->addEntry("Dark (Default)");
    themeCombo->addEntry("Light");
    themeCombo->addEntry("Auto (System)");
    themeCombo->addEntry("High Contrast");
    themeCombo->setValue(0);
    addView(themeCombo);
    y += 50;
    
    // Audio Settings Section
    auto audioTitle = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 580, y + 25), "Audio Settings (Display Only)");
    audioTitle->setFontColor(accentColor);
    audioTitle->setFont(VSTGUI::CFontDesc("Arial", 14, VSTGUI::kBoldFace));
    audioTitle->setTransparent(true);
    addView(audioTitle);
    y += 30;
    
    auto srLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 400, y + 20), "Sample Rate: 48000 Hz (host dependent)");
    srLabel->setFontColor(secondaryTextColor);
    srLabel->setFont(VSTGUI::CFontDesc("Arial", 11));
    srLabel->setTransparent(true);
    addView(srLabel);
    y += 25;
    
    auto bsLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 400, y + 20), "Block Size: 512 samples (host dependent)");
    bsLabel->setFontColor(secondaryTextColor);
    bsLabel->setFont(VSTGUI::CFontDesc("Arial", 11));
    bsLabel->setTransparent(true);
    addView(bsLabel);
    y += 25;
    
    auto polyLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 400, y + 20), "Max Polyphony: 64 voices");
    polyLabel->setFontColor(secondaryTextColor);
    polyLabel->setFont(VSTGUI::CFontDesc("Arial", 11));
    polyLabel->setTransparent(true);
    addView(polyLabel);
    y += 25;
    
    auto oversampleLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(leftCol, y, 400, y + 20), "Oversampling: 2x (fixed)");
    oversampleLabel->setFontColor(secondaryTextColor);
    oversampleLabel->setFont(VSTGUI::CFontDesc("Arial", 11));
    oversampleLabel->setTransparent(true);
    addView(oversampleLabel);
    y += 50;
    
    // Version Info
    auto versionLabel = new VSTGUI::CTextLabel(
        VSTGUI::CRect(leftCol, y, 580, y + 40),
        "Periodic Instruments v0.1.0\n"
        "VSTGUI4-based editor • 94 elemental voices\n"
        "© 2026 AlZrSe • MIT/Apache-2.0"
    );
    versionLabel->setFontColor(VSTGUI::CColor(0x60, 0x60, 0x68, 0xFF));
    versionLabel->setFont(VSTGUI::CFontDesc("Arial", 10));
    versionLabel->setTransparent(true);
    versionLabel->setStyle(VSTGUI::CTextLabel::kMultiLine);
    addView(versionLabel);
}

void SettingsView::draw(VSTGUI::CDrawContext* context) {
    // Draw background
    VSTGUI::CRect rect = getViewSize();
    context->setFillColor(backgroundColor);
    context->fillRect(rect);
    
    // Draw separator
    context->setFrameColor(VSTGUI::CColor(0x2A, 0x2A, 0x2E, 0xFF));
    context->setLineWidth(1);
    context->moveTo(VSTGUI::CPoint(20, 70));
    context->lineTo(VSTGUI::CPoint(rect.getWidth() - 20, 70));
    context->strokePath();
    
    VSTGUI::CViewContainer::draw(context);
}

} // namespace PeriodicInstruments