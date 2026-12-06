//
// Element Detail View - Shows detailed information for selected element
//

#pragma once

#include <cviewcontainer.h>
#include <cdrawcontext.h>
#include <cpoint.h>
#include <crect.h>
#include <cfont.h>
#include <ccolor.h>
#include <cstring.h>
#include <controls/ctextlabel.h>
#include <controls/cbuttons.h>
#include <controls/ccontrol.h>
#include <controls/icontrollistener.h>

#include <string>
#include <memory>

#include "knob_control.h"

namespace PeriodicInstruments {

// Element detail data (matching docs/elements.md)
struct ElementDetailData {
    const char* name;
    const char* symbol;
    const char* description;
    const char* signatureFx;
    const char* humanFeel;
    const char* orchestralColor;
    const char* dspMapping;
};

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