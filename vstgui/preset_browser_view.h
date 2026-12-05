//
// Preset Browser View - Placeholder for preset management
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