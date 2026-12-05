//
// Preset Browser View Implementation (Placeholder)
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

void PresetBrowserView::createPlaceholderUI() {
    // Title
    auto title = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 20, 580, 50), "Preset Browser");
    title->setFontColor(textColor);
    title->setFont(VSTGUI::CFontDesc("Arial", 20, VSTGUI::kBoldFace));
    title->setTransparent(true);
    addView(title);
    
    // Placeholder text
    auto placeholder = new VSTGUI::CTextLabel(
        VSTGUI::CRect(20, 80, 580, 200),
        "Preset Browser - Placeholder Implementation\n\n"
        "Features to be implemented:\n"
        "• Factory presets per element (94 elements × N presets)\n"
        "• User preset save/load/delete\n"
        "• Category filtering (Bass, Lead, Pad, FX, etc.)\n"
        "• Search by name, element, tags\n"
        "• Preset morphing/interpolation\n"
        "• Import/export preset banks\n"
        "• Random preset generator\n"
        "• Favorite/starred presets"
    );
    placeholder->setFontColor(secondaryTextColor);
    placeholder->setFont(VSTGUI::CFontDesc("Arial", 13));
    placeholder->setTransparent(true);
    placeholder->setStyle(VSTGUI::CTextLabel::kMultiLine);
    addView(placeholder);
    
    // Element filter dropdown (placeholder)
    auto filterLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 250, 200, 270), "Filter by Element:");
    filterLabel->setFontColor(textColor);
    filterLabel->setFont(VSTGUI::CFontDesc("Arial", 12));
    filterLabel->setTransparent(true);
    addView(filterLabel);
    
    // Category filter (placeholder)
    auto catLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(20, 290, 200, 310), "Category:");
    catLabel->setFontColor(textColor);
    catLabel->setFont(VSTGUI::CFontDesc("Arial", 12));
    catLabel->setTransparent(true);
    addView(catLabel);
    
    // Save/Load buttons (placeholder)
    auto saveButton = new VSTGUI::CButton(VSTGUI::CRect(20, 350, 150, 390), nullptr, 1001);
    saveButton->setTitle("Save Preset");
    saveButton->setFont(VSTGUI::CFontDesc("Arial", 12));
    addView(saveButton);
    
    auto loadButton = new VSTGUI::CButton(VSTGUI::CRect(170, 350, 300, 390), nullptr, 1002);
    loadButton->setTitle("Load Preset");
    loadButton->setFont(VSTGUI::CFontDesc("Arial", 12));
    addView(loadButton);
    
    // New/Delete buttons
    auto newButton = new VSTGUI::CButton(VSTGUI::CRect(20, 410, 150, 450), nullptr, 1003);
    newButton->setTitle("New Preset");
    newButton->setFont(VSTGUI::CFontDesc("Arial", 12));
    addView(newButton);
    
    auto deleteButton = new VSTGUI::CButton(VSTGUI::CRect(170, 410, 300, 450), nullptr, 1004);
    deleteButton->setTitle("Delete Preset");
    deleteButton->setFont(VSTGUI::CFontDesc("Arial", 12));
    addView(deleteButton);
}

void PresetBrowserView::draw(VSTGUI::CDrawContext* context) {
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