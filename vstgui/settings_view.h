//
// Settings View - Global plugin settings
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
#include <controls/ccontrol.h>
#include <controls/canimknob.h>
#include <controls/ccommbox.h>

namespace PeriodicInstruments {

class SettingsView final : public VSTGUI::CViewContainer {
public:
    explicit SettingsView(const VSTGUI::CRect& size);
    ~SettingsView() override;
    
    void draw(VSTGUI::CDrawContext* context) override;

private:
    void createSettingsUI();
    
    VSTGUI::CColor backgroundColor;
    VSTGUI::CColor textColor;
    VSTGUI::CColor secondaryTextColor;
    VSTGUI::CColor accentColor;
};

} // namespace PeriodicInstruments