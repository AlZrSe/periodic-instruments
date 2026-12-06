//
// Preset Browser View Implementation - Placeholder for preset management
//

#include "preset_browser_view.h"

namespace PeriodicInstruments {

PresetBrowserView::PresetBrowserView(const VSTGUI::CRect& size)
    : VSTGUI::CViewContainer(size)
    , backgroundColor(0x12, 0x12, 0x16, 0xFF)
    , textColor(0xF0, 0xF0, 0xF0, 0xFF)
    , secondaryTextColor(0xB4, 0xB4, 0xBE, 0xFF) {
    
    setBackgroundColor(backgroundColor);
    setMouseEnabled(true);
    setMouseableArea(size);
    
    createPlaceholderUI();
}

PresetBrowserView::~PresetBrowserView() = default;

void PresetBrowserView::draw(VSTGUI::CDrawContext* context) {
    VSTGUI::CViewContainer::draw(context);
    
    // Draw background
    VSTGUI::CRect viewRect = getViewSize();
    context->setFillColor(backgroundColor);
    context->drawRect(viewRect, VSTGUI::kDrawFilled);
}

void PresetBrowserView::createPlaceholderUI() {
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
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 20, 400, 50), VSTGUI::UTF8String("Preset Browser"));
    title->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 24, VSTGUI::kBoldFace)));
    title->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
    title->setTransparent(true);
    addView(title);
    
    // Placeholder text
    VSTGUI::UTF8String placeholder = "Preset browser coming soon...\n\nThis will include:\n• Factory presets per element\n• User preset save/load\n• Category filtering\n• Search functionality";
    auto placeholderLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 60, 600, 300), VSTGUI::UTF8String(placeholder));
    placeholderLabel->setFont(VSTGUI::CFontRef(new VSTGUI::CFontDesc("Arial", 14)));
    placeholderLabel->setFontColor(VSTGUI::CColor(0xB4, 0xB4, 0xBE, 0xFF));
    placeholderLabel->setTransparent(true);
    addView(placeholderLabel);
}

} // namespace PeriodicInstruments