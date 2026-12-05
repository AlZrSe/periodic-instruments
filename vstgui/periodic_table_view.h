//
// Periodic Table View - Custom VSTGUI view for rendering the periodic table
//

#pragma once

#include <vstgui4/vstgui/lib/cview.h>
#include <vstgui4/vstgui/lib/cdrawcontext.h>
#include <vstgui4/vstgui/lib/cpoint.h>
#include <vstgui4/vstgui/lib/crect.h>
#include <vstgui4/vstgui/lib/cfont.h>
#include <vstgui4/vstgui/lib/ccolor.h>
#include <vstgui4/vstgui/lib/cstring.h>
#include <vstgui4/vstgui/lib/ccolor.h>
#include <vstgui4/vstgui/lib/controls/ccontrol.h>
#include <vstgui4/vstgui/lib/controls/ccontrolListener.h>

#include <array>
#include <vector>
#include <cstdint>

namespace PeriodicInstruments {

// Element category for color coding
enum class ElementCategory {
    AlkaliMetal,
    AlkalineEarthMetal,
    TransitionMetal,
    PostTransitionMetal,
    Metalloid,
    Nonmetal,
    Halogen,
    NobleGas,
    Lanthanide,
    Actinide
};

// Element position in periodic table
struct ElementPosition {
    int group = 0;          // 1-18
    int period = 0;         // 1-7
    bool isFBlock = false;  // Lanthanide/Actinide
    int fBlockRow = 0;      // 0 or 1
    int fBlockCol = 0;      // 0-14
};

// Element data
struct ElementData {
    uint8_t atomicNumber = 0;
    const char* symbol = "";
    const char* name = "";
    ElementCategory category = ElementCategory::Nonmetal;
    ElementPosition position;
};

// Periodic table view class
class PeriodicTableView final : public VSTGUI::CView, public VSTGUI::CControlListener {
public:
    explicit PeriodicTableView(const VSTGUI::CRect& size);
    ~PeriodicTableView() override;
    
    // CView overrides
    void draw(VSTGUI::CDrawContext* context) override;
    void onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    void onMouseMoved(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    void onMouseExited(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override;
    bool onKeyDown(VSTGUI::VstKeyCode& keyCode) override;
    void setViewSize(const VSTGUI::CRect& rect) override;
    
    // Set listener for selection changes
    void setListener(VSTGUI::IControlListener* listener) { controlListener = listener; }
    
    // Selection
    void setSelectedElement(uint8_t atomicNumber);
    uint8_t getSelectedElement() const { return selectedElement; }
    uint8_t getHoveredElement() const { return hoveredElement; }
    
    // Keyboard navigation
    bool jumpToPeriod(int period);
    
    // Focus
    void takeFocus() override;
    void looseFocus() override;
    
    // Hit testing
    uint8_t hitTest(const VSTGUI::CPoint& point) const;
    
    // Get element data
    static const ElementData& getElementData(uint8_t atomicNumber);
    static ElementPosition calculatePosition(uint8_t atomicNumber);
    static ElementCategory getCategory(uint8_t atomicNumber);
    static VSTGUI::CColor getCategoryColor(ElementCategory category);
    
    // Layout
    void recalculateLayout();

private:
    // Drawing helpers
    void drawCell(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect, const ElementData& element, bool selected, bool hovered);
    void drawElementSymbol(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect, const ElementData& element, bool selected);
    void drawAtomicNumber(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect, uint8_t atomicNumber, bool selected);
    void drawFBlockLabels(VSTGUI::CDrawContext* context);
    void drawHydrogenDualModeIndicator(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect, bool selected);
    
    // Layout calculations
    struct LayoutMetrics {
        int32_t left = 0;
        int32_t top = 0;
        int32_t cellSize = 0;
        int32_t fBlockTop = 0;
        int32_t fBlockLeft = 0;
    };
    LayoutMetrics calculateLayout() const;
    VSTGUI::CRect getCellRect(const LayoutMetrics& metrics, const ElementPosition& pos) const;
    
    // Keyboard navigation helpers
    uint8_t navigateLeft(uint8_t current) const;
    uint8_t navigateRight(uint8_t current) const;
    uint8_t navigateUp(uint8_t current) const;
    uint8_t navigateDown(uint8_t current) const;
    uint8_t navigateHome(uint8_t current) const;
    uint8_t navigateEnd(uint8_t current) const;
    uint8_t navigatePageUp(uint8_t current) const;
    uint8_t navigatePageDown(uint8_t current) const;
    
    // Member variables
    uint8_t selectedElement = 1;
    uint8_t hoveredElement = 0;
    uint8_t focusedElement = 1;
    VSTGUI::IControlListener* controlListener = nullptr;
    LayoutMetrics cachedLayout;
    bool layoutValid = false;
    
    // Fonts
    std::shared_ptr<VSTGUI::CFontDesc> symbolFont;
    std::shared_ptr<VSTGUI::CFontDesc> numberFont;
    std::shared_ptr<VSTGUI::CFontDesc> labelFont;
    
    // Colors
    VSTGUI::CColor backgroundColor;
    VSTGUI::CColor selectedBorderColor;
    VSTGUI::CColor hoverColor;
    VSTGUI::CColor textColorNormal;
    VSTGUI::CColor textColorSelected;
    VSTGUI::CColor focusColor;
};

} // namespace PeriodicInstruments