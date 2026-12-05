//
// Element Detail View - Shows detailed information for selected element
//

#pragma once

#include <vstgui4/vstgui/lib/cviewcontainer.h>
#include <vstgui4/vstgui/lib/cdrawcontext.h>
#include <vstgui4/vstgui/lib/cpoint.h>
#include <vstgui4/vstgui/lib/crect.h>
#include <vstgui4/vstgui/lib/cfont.h>
#include <vstgui4/vstgui/lib/ccolor.h>
#include <vstgui4/vstgui/lib/cstring.h>
#include <vstgui4/vstgui/lib/controls/ctextlabel.h>
#include <vstgui4/vstgui/lib/controls/cbutton.h>
#include <vstgui4/vstgui/lib/controls/ccontrol.h>
#include <vstgui4/vstgui/lib/controls/ccontrolListener.h>

#include <string>
#include <memory>

#include "knob_control.h"

namespace PeriodicInstruments {

class ElementDetailView final : public VSTGUI::CViewContainer {
public:
    explicit ElementDetailView(const VSTGUI::CRect& size);
    ~ElementDetailView() override;
    
    void setElement(uint8_t atomicNumber);
    uint8_t getElement() const { return currentElement; }
    
    void setListener(VSTGUI::IControlListener* listener) { controlListener = listener; }
    
    // CViewContainer overrides
    void draw(VSTGUI::CDrawContext* context) override;
    
private:
    void updateContent();
    void createLabels();
    void createKnobs();
    void layoutContent();
    
    // Element data
    uint8_t currentElement = 1;
    VSTGUI::IControlListener* controlListener = nullptr;
    
    // UI elements
    std::unique_ptr<VSTGUI::CTextLabel> nameLabel;
    std::unique_ptr<VSTGUI::CTextLabel> symbolLabel;
    std::unique_ptr<VSTGUI::CTextLabel> atomicNumberLabel;
    std::unique_ptr<VSTGUI::CTextLabel> categoryLabel;
    std::unique_ptr<VSTGUI::CTextLabel> descriptionLabel;
    std::unique_ptr<VSTGUI::CTextLabel> signatureFxLabel;
    std::unique_ptr<VSTGUI::CTextLabel> humanFeelLabel;
    std::unique_ptr<VSTGUI::CTextLabel> orchestralColorLabel;
    std::unique_ptr<VSTGUI::CTextLabel> dspMappingLabel;
    
    // Enlarged macro knobs
    std::unique_ptr<KnobControl> massKnob;
    std::unique_ptr<KnobControl> reactivityKnob;
    std::unique_ptr<KnobControl> stateKnob;
    std::unique_ptr<KnobControl> radianceKnob;
    
    // Colors
    VSTGUI::CColor backgroundColor;
    VSTGUI::CColor textColor;
    VSTGUI::CColor secondaryTextColor;
    VSTGUI::CColor accentColor;
};

} // namespace PeriodicInstruments