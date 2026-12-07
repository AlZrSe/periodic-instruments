//
// Element Detail View - Shows detailed information for selected element
//

#pragma once

#include "vstgui_compat.h"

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
#include "knob_control.h"
#include "periodic_table_view.h"

#include <string>
#include <memory>

// Custom deleter for VSTGUI views that use forget() instead of delete
template<typename T>
struct VSTGUICustomDeleter {
    void operator()(T* ptr) const {
        if (ptr) ptr->forget();
    }
};

template<typename T>
using VSTGUIUniquePtr = std::unique_ptr<T, VSTGUICustomDeleter<T>>;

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
    
    std::string getCategoryString(ElementCategory cat);
    
    // Element data
    uint8_t currentElement = 1;
    VSTGUI::IControlListener* controlListener = nullptr;
    
    // UI elements
    VSTGUIUniquePtr<VSTGUI::CTextLabel> nameLabel;
    VSTGUIUniquePtr<VSTGUI::CTextLabel> symbolLabel;
    VSTGUIUniquePtr<VSTGUI::CTextLabel> atomicNumberLabel;
    VSTGUIUniquePtr<VSTGUI::CTextLabel> categoryLabel;
    VSTGUIUniquePtr<VSTGUI::CTextLabel> descriptionLabel;
    VSTGUIUniquePtr<VSTGUI::CTextLabel> signatureFxLabel;
    VSTGUIUniquePtr<VSTGUI::CTextLabel> humanFeelLabel;
    VSTGUIUniquePtr<VSTGUI::CTextLabel> orchestralColorLabel;
    VSTGUIUniquePtr<VSTGUI::CTextLabel> dspMappingLabel;
    
    // Enlarged macro knobs
    VSTGUIUniquePtr<KnobControl> massKnob;
    VSTGUIUniquePtr<KnobControl> reactivityKnob;
    VSTGUIUniquePtr<KnobControl> stateKnob;
    VSTGUIUniquePtr<KnobControl> radianceKnob;
    
    // Colors
    VSTGUI::CColor backgroundColor;
    VSTGUI::CColor textColor;
    VSTGUI::CColor secondaryTextColor;
    VSTGUI::CColor accentColor;
};

} // namespace PeriodicInstruments