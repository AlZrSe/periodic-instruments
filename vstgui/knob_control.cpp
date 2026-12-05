//
// Knob Control Implementation
//

#include "knob_control.h"
#include <algorithm>
#include <cmath>
#include <cstdio>

namespace PeriodicInstruments {

KnobControl::KnobControl(const VSTGUI::CRect& size, VSTGUI::IControlListener* listener, int32_t tag, const char* name)
    : VSTGUI::CControl(size, listener, tag)
    , name(name)
    , backgroundColor(0x1A, 0x1A, 0x1E, 0xFF)
    , trackColor(0x2A, 0x2A, 0x2E, 0xFF)
    , indicatorColor(0x00, 0x7A, 0xCC, 0xFF)
    , textColor(0xE0, 0xE0, 0xE8, 0xFF)
    , focusColor(0x00, 0x7A, 0xCC, 0xFF)
    , disabledColor(0x40, 0x40, 0x48, 0xFF) {
    
    setMouseEnabled(true);
    setMouseableArea(size);
    setWantFocus(true);
    
    // Create fonts
    valueFont = std::make_shared<VSTGUI::CFontDesc>("Arial", 11, VSTGUI::kBoldFace);
    nameFont = std::make_shared<VSTGUI::CFontDesc>("Arial", 10);
    
    displayValue = value;
    displayValueTarget = value;
}

KnobControl::~KnobControl() = default;

void KnobControl::draw(VSTGUI::CDrawContext* context) {
    VSTGUI::CRect rect = getViewSize();
    
    // Smooth animation for display value
    displayValue += (displayValueTarget - displayValue) * kSmoothingFactor;
    
    // Draw background circle
    drawKnobBackground(context, rect);
    
    // Draw track/arc
    drawKnobIndicator(context, rect);
    
    // Draw value label
    if (showValue) {
        drawValueLabel(context, rect);
    }
    
    // Draw name label
    drawNameLabel(context, rect);
    
    // Draw focus ring
    if (hasFocus()) {
        drawFocusRing(context, rect);
    }
}

void KnobControl::drawKnobBackground(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect) {
    // Calculate center and radius
    center.x = rect.getCenter().x;
    center.y = rect.getCenter().y;
    knobRadius = std::min(rect.getWidth(), rect.getHeight()) * 0.45f;
    
    // Draw outer circle (background)
    context->setFillColor(isEnabled() ? backgroundColor : disabledColor);
    context->setFrameColor(VSTGUI::CColor(0x0A, 0x0A, 0x0C, 0xFF));
    context->setLineWidth(1);
    context->drawEllipse(VSTGUI::CRect(
        center.x - knobRadius, center.y - knobRadius,
        center.x + knobRadius, center.y + knobRadius
    ), VSTGUI::kDrawFilledAndStroked);
    
    // Draw inner track circle
    float trackRadius = knobRadius * 0.75f;
    context->setFillColor(trackColor);
    context->setFrameColor(VSTGUI::CColor(0x1A, 0x1A, 0x1E, 0xFF));
    context->setLineWidth(1);
    context->drawEllipse(VSTGUI::CRect(
        center.x - trackRadius, center.y - trackRadius,
        center.x + trackRadius, center.y + trackRadius
    ), VSTGUI::kDrawFilledAndStroked);
}

void KnobControl::drawKnobIndicator(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect) {
    float angle = valueToAngle(displayValue);
    
    // Draw value arc
    float trackRadius = knobRadius * 0.75f;
    float arcWidth = 6.0f;
    
    // Background arc (full circle)
    context->setFrameColor(VSTGUI::CColor(0x3A, 0x3A, 0x3E, 0xFF));
    context->setLineWidth(arcWidth);
    context->setLineStyle(VSTGUI::kLineSolid);
    context->drawEllipseArc(
        VSTGUI::CRect(center.x - trackRadius, center.y - trackRadius,
                      center.x + trackRadius, center.y + trackRadius),
        -M_PI_2, 2 * M_PI
    );
    
    // Value arc
    VSTGUI::CColor arcColor = isEnabled() ? indicatorColor : disabledColor;
    context->setFrameColor(arcColor);
    context->setLineWidth(arcWidth);
    context->setLineCap(VSTGUI::kLineCapRound);
    context->drawEllipseArc(
        VSTGUI::CRect(center.x - trackRadius, center.y - trackRadius,
                      center.x + trackRadius, center.y + trackRadius),
        -M_PI_2, angle
    );
    
    // Draw indicator line
    float indicatorLength = trackRadius * 0.85f;
    float indicatorX = center.x + indicatorLength * std::cos(angle - M_PI_2);
    float indicatorY = center.y + indicatorLength * std::sin(angle - M_PI_2);
    
    context->setFrameColor(arcColor);
    context->setLineWidth(2);
    context->moveTo(center);
    context->lineTo(VSTGUI::CPoint(indicatorX, indicatorY));
    context->strokePath();
    
    // Draw center dot
    context->setFillColor(arcColor);
    float dotRadius = 4.0f;
    context->fillEllipse(VSTGUI::CRect(
        center.x - dotRadius, center.y - dotRadius,
        center.x + dotRadius, center.y + dotRadius
    ));
}

void KnobControl::drawValueLabel(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect) {
    std::string displayStr = getDisplayString();
    VSTGUI::CString str(displayStr.c_str());
    
    context->setFont(valueFont.get());
    context->setFontColor(isEnabled() ? textColor : disabledColor);
    
    // Position below knob
    VSTGUI::CRect valueRect(
        rect.left,
        center.y + knobRadius + 4,
        rect.right,
        center.y + knobRadius + 20
    );
    context->drawString(str, valueRect, VSTGUI::kCenterText);
}

void KnobControl::drawNameLabel(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect) {
    if (name.empty()) return;
    
    VSTGUI::CString str(name.c_str());
    context->setFont(nameFont.get());
    context->setFontColor(VSTGUI::CColor(0x90, 0x90, 0x98, 0xFF));
    
    // Position above knob
    VSTGUI::CRect nameRect(
        rect.left,
        center.y - knobRadius - 20,
        rect.right,
        center.y - knobRadius - 4
    );
    context->drawString(str, nameRect, VSTGUI::kCenterText);
}

void KnobControl::drawFocusRing(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect) {
    context->setFrameColor(focusColor);
    context->setLineWidth(2);
    context->setLineStyle(VSTGUI::kLineSolid);
    context->drawEllipse(VSTGUI::CRect(
        center.x - knobRadius - 3, center.y - knobRadius - 3,
        center.x + knobRadius + 3, center.y + knobRadius + 3
    ));
}

void KnobControl::onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    if (!isEnabled()) return;
    
    startDrag(where);
    
    // Check for modifier keys
    fineAdjustment = (buttons & VSTGUI::kShift) != 0;
    
    // Begin edit
    beginEdit();
    valueChanged(this);
}

void KnobControl::onMouseMoved(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    if (!dragging || !isEnabled()) return;
    
    updateDrag(where);
    valueChanged(this);
}

void KnobControl::onMouseUp(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    if (!dragging) return;
    
    endDrag();
    endEdit();
}

void KnobControl::onMouseExited(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    // Continue dragging even if mouse leaves the control
}

bool KnobControl::onWheel(const VSTGUI::CPoint& where, const VSTGUI::CMouseWheelAxis& axis, float distance, const VSTGUI::CButtonState& buttons) {
    if (!isEnabled()) return false;
    
    beginEdit();
    
    float step = fineAdjustment ? 0.005f : 0.02f;
    float newValue = value + distance * step;
    newValue = std::clamp(newValue, minValue, maxValue);
    
    setValueNormalized(newValue);
    displayValueTarget = newValue;
    
    valueChanged(this);
    endEdit();
    
    return true;
}

void KnobControl::setViewSize(const VSTGUI::CRect& rect) {
    VSTGUI::CControl::setViewSize(rect);
    setMouseableArea(rect);
}

void KnobControl::takeFocus() {
    VSTGUI::CControl::takeFocus();
    invalid();
}

void KnobControl::looseFocus() {
    VSTGUI::CControl::looseFocus();
    invalid();
}

void KnobControl::setValueNormalized(float newValue) {
    newValue = std::clamp(newValue, minValue, maxValue);
    if (std::abs(value - newValue) > 0.0001f) {
        value = newValue;
        displayValueTarget = newValue;
        setDirty(true);
    }
}

std::string KnobControl::getDisplayString() const {
    float plainValue = normalizedToPlain(displayValue);
    char buffer[32];
    
    switch (valueFormat) {
        case ValueFormat::dB: {
            if (plainValue <= 0.0f) {
                snprintf(buffer, sizeof(buffer), "-inf dB");
            } else {
                float db = 20.0f * std::log10(plainValue * 2.0f); // 0.5 = 0dB, 1.0 = +6dB
                snprintf(buffer, sizeof(buffer), "%.1f dB", db);
            }
            break;
        }
        case ValueFormat::Percentage: {
            snprintf(buffer, sizeof(buffer), "%.0f%%", plainValue * 100.0f);
            break;
        }
        case ValueFormat::Linear:
        default: {
            snprintf(buffer, sizeof(buffer), "%.2f", plainValue);
            break;
        }
    }
    return buffer;
}

float KnobControl::normalizedToPlain(float normalized) const {
    return minValue + normalized * (maxValue - minValue);
}

float KnobControl::plainToNormalized(float plain) const {
    if (maxValue <= minValue) return 0.0f;
    return (plain - minValue) / (maxValue - minValue);
}

float KnobControl::valueToAngle(float normalized) const {
    // Map 0.0-1.0 to -150° to +150° (300° range, leaving gap at bottom)
    const float startAngle = -150.0f * M_PI / 180.0f;
    const float endAngle = 150.0f * M_PI / 180.0f;
    return startAngle + normalized * (endAngle - startAngle);
}

float KnobControl::angleToValue(float angle) const {
    const float startAngle = -150.0f * M_PI / 180.0f;
    const float endAngle = 150.0f * M_PI / 180.0f;
    float range = endAngle - startAngle;
    float normalized = (angle - startAngle) / range;
    return std::clamp(normalized, 0.0f, 1.0f);
}

void KnobControl::startDrag(const VSTGUI::CPoint& where) {
    dragging = true;
    dragStart = where;
    dragStartValue = value;
    
    // Calculate initial angle from mouse position
    float dx = where.x - center.x;
    float dy = where.y - center.y;
    float angle = std::atan2(dy, dx);
    dragStartValue = angleToValue(angle);
}

void KnobControl::updateDrag(const VSTGUI::CPoint& where) {
    if (!dragging) return;
    
    // Calculate value from mouse position
    float newValue = calculateValueFromMouse(where);
    
    // Apply fine adjustment
    if (fineAdjustment) {
        // Fine: smaller steps
        newValue = dragStartValue + (newValue - dragStartValue) * 0.1f;
    }
    
    newValue = std::clamp(newValue, 0.0f, 1.0f);
    setValueNormalized(newValue);
}

void KnobControl::endDrag() {
    dragging = false;
    fineAdjustment = false;
}

float KnobControl::calculateValueFromMouse(const VSTGUI::CPoint& where) const {
    // Calculate angle from center to mouse
    float dx = where.x - center.x;
    float dy = where.y - center.y;
    float angle = std::atan2(dy, dx);
    return angleToValue(angle);
}

} // namespace PeriodicInstruments