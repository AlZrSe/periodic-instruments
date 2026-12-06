//
// Preset Browser View - Placeholder for preset management
//

#pragma once

#include <cviewcontainer.h>
#include <cdrawcontext.h>
#include <crect.h>
#include <cfont.h>
#include <ccolor.h>
#include <cstring.h>
#include <controls/ctextlabel.h>
#include <controls/cbuttons.h>

namespace PeriodicInstruments {

class PresetBrowserView final : public VSTGUI::CViewContainer {
public:
    explicit PresetBrowserView(const VSTGUI::CRect& size);
    ~PresetBrowserView() override;
    
    void draw(VSTGUI::CDrawContext* context) override;

private:
    void createPlaceholderUI();
    
    VSTGUI::CColor backgroundColor;
    VSTGUI::CColor textColor;
    VSTGUI::CColor secondaryTextColor;
};

} // namespace PeriodicInstruments