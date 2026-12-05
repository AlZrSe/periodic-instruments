//
// Knob Control - Custom rotary knob for macro parameters
//

#pragma once

#include <vstgui4/vstgui/lib/controls/ccontrol.h>
#include <vstgui4/vstgui/lib/cdrawcontext.h>
#include <vstgui4/vstgui/lib/crect.h>
#include <vstgui4/vstgui/lib/cpoint.h>
#include <vstgui4/vstgui/lib/cfont.h>
#include <vstgui4/vstgui/lib/ccolor.h>
#include <vstgui4/vstgui/lib/cstring.h>
#include <vstgui4/vstgui/lib/cbitmap.h>

#include <string>
#include <functional>

namespace PeriodicInstruments {

class KnobControl final : public VSTGUI::CControl {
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
    void onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    void onMouseMoved(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    void onMouseUp(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    void onMouseExited(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    bool onWheel(const VSTGUI::CPoint& where, const VSTGUI::CMouseWheelAxis& axis, float distance, const VSTGUI::CButtonState& buttons) override;
    void setViewSize(const VSTGUI::CRect& rect) override;
    void takeFocus() override;
    void looseFocus() override;
    
    // Value handling
    void setValueNormalized(float value);
    float getValueNormalized() const { return value; }
    
    // Configuration
    void setShowValue(bool show) { showValue = show; }
    void setValueFormat(ValueFormat format) { valueFormat = format; }
    void setRange(float min, float max) { minValue = min; maxValue = max; }
    void setDefaultValue(float value) { defaultValue = value; }
    
    // Get display string
    std::string getDisplayString() const;
    
    // Accessibility
    void setAccessibilityName(const std::string& name) { accessibilityName = name; }

private:
    // Drawing
    void drawKnobBackground(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect);
    void drawKnobIndicator(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect);
    void drawValueLabel(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect);
    void drawNameLabel(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect);
    void drawFocusRing(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect);
    
    // Value conversion
    float normalizedToPlain(float normalized) const;
    float plainToNormalized(float plain) const;
    float valueToAngle(float normalized) const;
    float angleToValue(float angle) const;
    
    // Mouse handling
    void startDrag(const VSTGUI::CPoint& where);
    void updateDrag(const VSTGUI::CPoint& where);
    void endDrag();
    float calculateValueFromMouse(const VSTGUI::CPoint& where) const;
    
    // Member variables
    float value = 0.5f;
    float minValue = 0.0f;
    float maxValue = 1.0f;
    float defaultValue = 0.5f;
    
    ValueFormat valueFormat = ValueFormat::Linear;
    bool showValue = false;
    
    // Drag state
    bool dragging = false;
    VSTGUI::CPoint dragStart;
    float dragStartValue = 0.0f;
    bool fineAdjustment = false;
    
    // Visual
    float knobRadius = 0.0f;
    VSTGUI::CPoint center;
    
    // Colors
    VSTGUI::CColor backgroundColor;
    VSTGUI::CColor trackColor;
    VSTGUI::CColor indicatorColor;
    VSTGUI::CColor textColor;
    VSTGUI::CColor focusColor;
    VSTGUI::CColor disabledColor;
    
    // Fonts
    std::shared_ptr<VSTGUI::CFontDesc> valueFont;
    std::shared_ptr<VSTGUI::CFontDesc> nameFont;
    
    // Labels
    std::string name;
    std::string accessibilityName;
    
    // Animation for smooth visual updates
    float displayValue = 0.5f;
    float displayValueTarget = 0.5f;
    static constexpr float kSmoothingFactor = 0.15f;
};

} // namespace PeriodicInstruments