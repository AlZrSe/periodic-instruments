//
// Settings View - Global plugin settings
//

#pragma once

#include <vstgui4/vstgui/lib/cviewcontainer.h>
#include <vstgui4/vstgui/lib/cdrawcontext.h>
#include <vstgui4/vstgui/lib/crect.h>
#include <vstgui4/vstgui/lib/cfont.h>
#include <vstgui4/vstgui/lib/ccolor.h>
#include <vstgui4/vstgui/lib/cstring.h>
#include <vstgui4/vstgui/lib/controls/ctextlabel.h>
#include <vstgui4/vstgui/lib/controls/cbutton.h>
#include <vstgui4/vstgui/lib/controls/ccontrol.h>
#include <vstgui4/vstgui/lib/controls/canimknob.h>
#include <vstgui4/vstgui/lib/controls/ccommbox.h>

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