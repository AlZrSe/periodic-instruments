//
// Knob Control Implementation - Wrapper around VSTGUI's built-in CKnob
//

#include "knob_control.h"
#include <cmath>
#include <algorithm>
#include <sstream>
#include <iomanip>
#include <cdrawcontext.h>
#include <cfont.h>
#include <ccolor.h>
#include <cstring.h>
#include <cdrawdefs.h>
#include <events.h>
#include <controls/cknob.h>
#include <controls/icontrollistener.h>

namespace PeriodicInstruments {

KnobControl::KnobControl(const VSTGUI::CRect& size, VSTGUI::IControlListener* listener, int32_t tag, const char* name)
    : VSTGUI::CKnob(size, listener, tag, nullptr, nullptr, VSTGUI::CPoint(0, 0), VSTGUI::CKnob::kHandleCircleDrawing)
    , value(0.5f)
    , defaultValue(0.5f)
    , valueFormat(ValueFormat::Linear)
    , showValue(false)
    , showName(true)
    , name(name ? name : "")
    , accessibilityName("")
{
    // Configure knob
    setMin(0.0f);
    setMax(1.0f);
    setValue(value);
    
    // Configure appearance
    setDrawStyle(VSTGUI::CKnob::kHandleCircleDrawing | VSTGUI::CKnob::kCoronaDrawing);
    setCoronaColor(VSTGUI::CColor(0x00, 0x7A, 0xCC, 0xFF)); // Blue accent
    setCoronaInset(2.0f);
    setHandleLineWidth(2.0f);
    
    // Set tag for parameter identification
    setTag(tag);
}

KnobControl::~KnobControl() = default;

void KnobControl::draw(VSTGUI::CDrawContext* context) {
    // Call base draw for knob rendering
    VSTGUI::CKnob::draw(context);
    
    // Draw name label below knob if enabled
    if (showName && !name.empty()) {
        VSTGUI::CRect rect = getViewSize();
        VSTGUI::CRect nameRect(rect.left, rect.bottom - 20, rect.right, rect.bottom);
        
        context->setFont(VSTGUI::kNormalFont);
        context->setFontColor(VSTGUI::CColor(0xB4, 0xB4, 0xBE, 0xFF));
        VSTGUI::UTF8String utf8Name(name.c_str());
        context->drawString(utf8Name, nameRect, VSTGUI::CHoriTxtAlign::kCenterText);
    }
    
    // Draw value below name if enabled
    if (showValue) {
        VSTGUI::CRect rect = getViewSize();
        VSTGUI::CRect valueRect(rect.left, rect.bottom - 40, rect.right, rect.bottom - 20);
        
        context->setFont(VSTGUI::kNormalFont);
        context->setFontColor(VSTGUI::CColor(0xF0, 0xF0, 0xF0, 0xFF));
        VSTGUI::UTF8String valueStr = getDisplayString();
        context->drawString(valueStr, valueRect, VSTGUI::CHoriTxtAlign::kCenterText);
    }
}

VSTGUI::CMouseEventResult KnobControl::onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    // Check for modifier keys
    if (buttons.isControlSet()) {
        // Ctrl/Cmd + click = reset to default
        setValueNormalized(defaultValue);
        valueChanged();
        return VSTGUI::kMouseEventHandled;
    }
    
    return VSTGUI::CKnob::onMouseDown(where, buttons);
}

VSTGUI::CMouseEventResult KnobControl::onMouseUp(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    return VSTGUI::CKnob::onMouseUp(where, buttons);
}

VSTGUI::CMouseEventResult KnobControl::onMouseMoved(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    return VSTGUI::CKnob::onMouseMoved(where, buttons);
}

VSTGUI::CMouseEventResult KnobControl::onMouseCancel() {
    return VSTGUI::CKnob::onMouseCancel();
}

void KnobControl::onMouseWheelEvent(VSTGUI::MouseWheelEvent& event) {
    // Check for shift modifier (event.modifiers is a VSTGUI::Modifiers struct)
    if (event.modifiers.has(VSTGUI::ModifierKey::Shift)) {
        // Fine adjustment with shift+wheel
        float currentValue = getValueNormalized();
        float newValue = currentValue + (event.deltaY > 0 ? 0.005f : -0.005f);
        setValueNormalized(std::clamp(newValue, 0.0f, 1.0f));
        valueChanged();
        return;
    }
    
    VSTGUI::CKnob::onMouseWheelEvent(event);
}

void KnobControl::setViewSize(const VSTGUI::CRect& rect, bool invalid) {
    VSTGUI::CKnob::setViewSize(rect, invalid);
}

void KnobControl::valueChanged() {
    // Update internal value from base class
    value = plainToNormalized(getValue());
    
    // Notify listener
    if (listener) {
        listener->valueChanged(this);
    }
    
    invalid();
}

void KnobControl::setValueNormalized(float normalizedValue) {
    float plainValue = normalizedToPlain(std::clamp(normalizedValue, 0.0f, 1.0f));
    setValue(plainValue);
    value = std::clamp(normalizedValue, 0.0f, 1.0f);
    invalid();
}

float KnobControl::normalizedToPlain(float normalized) const {
    float minVal = getMin();
    float maxVal = getMax();
    return minVal + normalized * (maxVal - minVal);
}

float KnobControl::plainToNormalized(float plain) const {
    float minVal = getMin();
    float maxVal = getMax();
    if (maxVal <= minVal) return 0.0f;
    return std::clamp((plain - minVal) / (maxVal - minVal), 0.0f, 1.0f);
}

VSTGUI::UTF8String KnobControl::getDisplayString() const {
    char buffer[64];
    switch (valueFormat) {
        case ValueFormat::dB: {
            float plain = getValue();
            if (plain <= 0.0f) {
                return VSTGUI::UTF8String("-inf dB");
            }
            float dB = 20.0f * std::log10(plain / 1.0f);
            snprintf(buffer, sizeof(buffer), "%.1f dB", dB);
            return VSTGUI::UTF8String(buffer);
        }
        case ValueFormat::Percentage: {
            int percent = static_cast<int>(std::round(value * 100.0f));
            snprintf(buffer, sizeof(buffer), "%d%%", percent);
            return VSTGUI::UTF8String(buffer);
        }
        case ValueFormat::Linear:
        default: {
            snprintf(buffer, sizeof(buffer), "%.2f", value);
            return VSTGUI::UTF8String(buffer);
        }
    }
}

} // namespace PeriodicInstruments