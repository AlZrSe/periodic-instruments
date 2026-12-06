//
// Knob Control - Wrapper around VSTGUI's built-in CKnob
//

#pragma once

#include <controls/cknob.h>
#include <cbitmap.h>

namespace PeriodicInstruments {

class KnobControl final : public VSTGUI::CKnob {
public:
    enum class ValueFormat {
        Linear,    // 0.0 - 1.0
        dB,        // -inf to +6dB
        Percentage // 0% - 100%
    };

    KnobControl(const VSTGUI::CRect& size, VSTGUI::IControlListener* listener, int32_t tag, const char* name);
    ~KnobControl() override;

    // CControl overrides
    void draw(VSTGUI::CDrawContext* context) override;
    VSTGUI::CMouseEventResult onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    VSTGUI::CMouseEventResult onMouseUp(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    VSTGUI::CMouseEventResult onMouseMoved(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    VSTGUI::CMouseEventResult onMouseCancel() override;
    void onWheel(const VSTGUI::CPoint& where, const VSTGUI::CMouseWheelAxis& axis, float distance, const VSTGUI::CButtonState& buttons) override;
    void setViewSize(const VSTGUI::CRect& rect, bool invalid = true) override;
    void valueChanged() override;
    
    // Value handling
    void setValueNormalized(float value);
    float getValueNormalized() const { return value; }
    
    // Configuration
    void setShowValue(bool show) { showValue = show; }
    void setValueFormat(ValueFormat format) { valueFormat = format; }
    void setRange(float min, float max) { setMin(min); setMax(max); }
    void setDefaultValue(float value) { defaultValue = value; }
    
    // Get display string
    VSTGUI::UTF8String getDisplayString() const;
    
    // Accessibility
    void setAccessibilityName(const std::string& name) { accessibilityName = name; }
    
    // Name/label
    void setName(const char* name) { this->name = name; }
    const char* getName() const { return name.c_str(); }

private:
    // Value conversion
    float normalizedToPlain(float normalized) const;
    float plainToNormalized(float plain) const;
    
    // Value display
    void updateDisplay();
    
    // Member variables
    float value = 0.5f;
    float defaultValue = 0.5f;
    
    ValueFormat valueFormat = ValueFormat::Linear;
    bool showValue = false;
    
    // Visual
    bool showName = true;
    
    // Labels
    std::string name;
    std::string accessibilityName;
};

} // namespace PeriodicInstruments