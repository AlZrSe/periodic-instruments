//
// Periodic Table View Implementation
//

#include "periodic_table_view.h"
#include <algorithm>
#include <cmath>
#include <cgraphicstransform.h>
#include <vstkeycode.h>

namespace PeriodicInstruments {

// Element data array (indexed by atomic number 1-94)
// Format: {atomicNumber, symbol, name, category} - positions are filled in by
// initElementPositions() at construction time.
static ElementData elementDataArray[95] = {
    {0, "", "", ElementCategory::Nonmetal}, // 0: placeholder
    {1, "H", "Hydrogen", ElementCategory::AlkaliMetal},      // 1
    {2, "He", "Helium", ElementCategory::NobleGas},          // 2
    {3, "Li", "Lithium", ElementCategory::AlkaliMetal},      // 3
    {4, "Be", "Beryllium", ElementCategory::AlkalineEarthMetal}, // 4
    {5, "B", "Boron", ElementCategory::Metalloid},           // 5
    {6, "C", "Carbon", ElementCategory::Nonmetal},           // 6
    {7, "N", "Nitrogen", ElementCategory::Nonmetal},         // 7
    {8, "O", "Oxygen", ElementCategory::Nonmetal},           // 8
    {9, "F", "Fluorine", ElementCategory::Halogen},          // 9
    {10, "Ne", "Neon", ElementCategory::NobleGas},           // 10
    {11, "Na", "Sodium", ElementCategory::AlkaliMetal},      // 11
    {12, "Mg", "Magnesium", ElementCategory::AlkalineEarthMetal}, // 12
    {13, "Al", "Aluminium", ElementCategory::PostTransitionMetal}, // 13
    {14, "Si", "Silicon", ElementCategory::Metalloid},       // 14
    {15, "P", "Phosphorus", ElementCategory::Nonmetal},      // 15
    {16, "S", "Sulfur", ElementCategory::Nonmetal},          // 16
    {17, "Cl", "Chlorine", ElementCategory::Halogen},        // 17
    {18, "Ar", "Argon", ElementCategory::NobleGas},          // 18
    {19, "K", "Potassium", ElementCategory::AlkaliMetal},    // 19
    {20, "Ca", "Calcium", ElementCategory::AlkalineEarthMetal}, // 20
    {21, "Sc", "Scandium", ElementCategory::TransitionMetal}, // 21
    {22, "Ti", "Titanium", ElementCategory::TransitionMetal}, // 22
    {23, "V", "Vanadium", ElementCategory::TransitionMetal}, // 23
    {24, "Cr", "Chromium", ElementCategory::TransitionMetal}, // 24
    {25, "Mn", "Manganese", ElementCategory::TransitionMetal}, // 25
    {26, "Fe", "Iron", ElementCategory::TransitionMetal},    // 26
    {27, "Co", "Cobalt", ElementCategory::TransitionMetal},  // 27
    {28, "Ni", "Nickel", ElementCategory::TransitionMetal},  // 28
    {29, "Cu", "Copper", ElementCategory::TransitionMetal},  // 29
    {30, "Zn", "Zinc", ElementCategory::TransitionMetal},    // 30
    {31, "Ga", "Gallium", ElementCategory::PostTransitionMetal}, // 31
    {32, "Ge", "Germanium", ElementCategory::Metalloid},     // 32
    {33, "As", "Arsenic", ElementCategory::Metalloid},       // 33
    {34, "Se", "Selenium", ElementCategory::Nonmetal},       // 34
    {35, "Br", "Bromine", ElementCategory::Halogen},         // 35
    {36, "Kr", "Krypton", ElementCategory::NobleGas},        // 36
    {37, "Rb", "Rubidium", ElementCategory::AlkaliMetal},    // 37
    {38, "Sr", "Strontium", ElementCategory::AlkalineEarthMetal}, // 38
    {39, "Y", "Yttrium", ElementCategory::TransitionMetal},  // 39
    {40, "Zr", "Zirconium", ElementCategory::TransitionMetal}, // 40
    {41, "Nb", "Niobium", ElementCategory::TransitionMetal}, // 41
    {42, "Mo", "Molybdenum", ElementCategory::TransitionMetal}, // 42
    {43, "Tc", "Technetium", ElementCategory::TransitionMetal}, // 43
    {44, "Ru", "Ruthenium", ElementCategory::TransitionMetal}, // 44
    {45, "Rh", "Rhodium", ElementCategory::TransitionMetal}, // 45
    {46, "Pd", "Palladium", ElementCategory::TransitionMetal}, // 46
    {47, "Ag", "Silver", ElementCategory::TransitionMetal},  // 47
    {48, "Cd", "Cadmium", ElementCategory::TransitionMetal}, // 48
    {49, "In", "Indium", ElementCategory::PostTransitionMetal}, // 49
    {50, "Sn", "Tin", ElementCategory::PostTransitionMetal}, // 50
    {51, "Sb", "Antimony", ElementCategory::Metalloid},      // 51
    {52, "Te", "Tellurium", ElementCategory::Metalloid},     // 52
    {53, "I", "Iodine", ElementCategory::Halogen},           // 53
    {54, "Xe", "Xenon", ElementCategory::NobleGas},          // 54
    {55, "Cs", "Cesium", ElementCategory::AlkaliMetal},      // 55
    {56, "Ba", "Barium", ElementCategory::AlkalineEarthMetal}, // 56
    {57, "La", "Lanthanum", ElementCategory::Lanthanide},    // 57
    {58, "Ce", "Cerium", ElementCategory::Lanthanide},       // 58
    {59, "Pr", "Praseodymium", ElementCategory::Lanthanide}, // 59
    {60, "Nd", "Neodymium", ElementCategory::Lanthanide},    // 60
    {61, "Pm", "Promethium", ElementCategory::Lanthanide},   // 61
    {62, "Sm", "Samarium", ElementCategory::Lanthanide},     // 62
    {63, "Eu", "Europium", ElementCategory::Lanthanide},     // 63
    {64, "Gd", "Gadolinium", ElementCategory::Lanthanide},   // 64
    {65, "Tb", "Terbium", ElementCategory::Lanthanide},      // 65
    {66, "Dy", "Dysprosium", ElementCategory::Lanthanide},   // 66
    {67, "Ho", "Holmium", ElementCategory::Lanthanide},      // 67
    {68, "Er", "Erbium", ElementCategory::Lanthanide},       // 68
    {69, "Tm", "Thulium", ElementCategory::Lanthanide},      // 69
    {70, "Yb", "Ytterbium", ElementCategory::Lanthanide},    // 70
    {71, "Lu", "Lutetium", ElementCategory::Lanthanide},     // 71
    {72, "Hf", "Hafnium", ElementCategory::TransitionMetal}, // 72
    {73, "Ta", "Tantalum", ElementCategory::TransitionMetal}, // 73
    {74, "W", "Tungsten", ElementCategory::TransitionMetal}, // 74
    {75, "Re", "Rhenium", ElementCategory::TransitionMetal}, // 75
    {76, "Os", "Osmium", ElementCategory::TransitionMetal},  // 76
    {77, "Ir", "Iridium", ElementCategory::TransitionMetal}, // 77
    {78, "Pt", "Platinum", ElementCategory::TransitionMetal}, // 78
    {79, "Au", "Gold", ElementCategory::TransitionMetal},    // 79
    {80, "Hg", "Mercury", ElementCategory::TransitionMetal}, // 80
    {81, "Tl", "Thallium", ElementCategory::PostTransitionMetal}, // 81
    {82, "Pb", "Lead", ElementCategory::PostTransitionMetal}, // 82
    {83, "Bi", "Bismuth", ElementCategory::PostTransitionMetal}, // 83
    {84, "Po", "Polonium", ElementCategory::Metalloid},      // 84
    {85, "At", "Astatine", ElementCategory::Halogen},        // 85
    {86, "Rn", "Radon", ElementCategory::NobleGas},          // 86
    {87, "Fr", "Francium", ElementCategory::AlkaliMetal},    // 87
    {88, "Ra", "Radium", ElementCategory::AlkalineEarthMetal}, // 88
    {89, "Ac", "Actinium", ElementCategory::Actinide},       // 89
    {90, "Th", "Thorium", ElementCategory::Actinide},        // 90
    {91, "Pa", "Protactinium", ElementCategory::Actinide},   // 91
    {92, "U", "Uranium", ElementCategory::Actinide},         // 92
    {93, "Np", "Neptunium", ElementCategory::Actinide},      // 93
    {94, "Pu", "Plutonium", ElementCategory::Actinide},      // 94
};

// Compute the position of an element in the periodic table (Z = 1..103 supported)
static ElementPosition positionForElement(uint8_t z) {
    ElementPosition pos;
    
    // f-block: Lanthanides (57-71) and Actinides (89-103)
    if (z >= 57 && z <= 71) {
        pos.isFBlock = true;
        pos.fBlockRow = 0;
        pos.fBlockCol = z - 57;
        pos.period = 6;
        return pos;
    }
    if (z >= 89 && z <= 103) {
        pos.isFBlock = true;
        pos.fBlockRow = 1;
        pos.fBlockCol = z - 89;
        pos.period = 7;
        return pos;
    }
    
    // Main table
    if (z == 1) { pos.group = 1; pos.period = 1; }          // H
    else if (z == 2) { pos.group = 18; pos.period = 1; }    // He
    else if (z <= 10) {                                     // Period 2: Li..Ne
        pos.period = 2;
        pos.group = (z <= 4) ? (z - 2) : (z + 8);
    } else if (z <= 18) {                                   // Period 3: Na..Ar
        pos.period = 3;
        pos.group = (z <= 12) ? (z - 10) : z;
    } else if (z <= 36) {                                   // Period 4: K..Kr
        pos.period = 4;
        pos.group = z - 18;
    } else if (z <= 54) {                                   // Period 5: Rb..Xe
        pos.period = 5;
        pos.group = z - 36;
    } else if (z <= 56) {                                   // Period 6: Cs, Ba
        pos.period = 6;
        pos.group = z - 54;
    } else if (z <= 86) {                                   // Period 6: Hf..Rn
        pos.period = 6;
        pos.group = z - 68;
    } else if (z <= 88) {                                   // Period 7: Fr, Ra
        pos.period = 7;
        pos.group = z - 86;
    } else {                                               // Period 7: Rf..
        pos.period = 7;
        pos.group = z - 100;
    }
    return pos;
}

static void initElementPositions() {
    static bool initialized = false;
    if (initialized) return;
    for (uint8_t z = 1; z <= 94; ++z) {
        elementDataArray[z].position = positionForElement(z);
    }
    initialized = true;
}

PeriodicTableView::PeriodicTableView(const VSTGUI::CRect& size)
    : VSTGUI::CView(VSTGUI::CRect(0, 0, 1024, 768))
    , backgroundColor(0x12, 0x12, 0x16, 0xFF)
    , selectedBorderColor(0xFF, 0xFF, 0xFF, 0xFF)
    , hoverColor(0xFF, 0xFF, 0xFF, 0x33)
    , textColorNormal(0x0F, 0x0F, 0x12, 0xFF)
    , textColorSelected(0xFF, 0xFF, 0xFF, 0xFF)
    , focusColor(0x00, 0x7A, 0xCC, 0xFF)
    , hasValidSize(true) {
    
    // Use VSTGUI's global fonts - they are initialized by VSTGUI::init() and
    // managed by VSTGUI itself (no ownership issues).
    symbolFont = VSTGUI::kNormalFontBig;
    numberFont = VSTGUI::kNormalFontSmaller;
    labelFont = VSTGUI::kNormalFontSmall;
    
    // Fill in the periodic table positions (group/period/f-block) once
    initElementPositions();
    
    recalculateLayout();
    hasValidSize = true;
}

PeriodicTableView::~PeriodicTableView() = default;

void PeriodicTableView::draw(VSTGUI::CDrawContext* context) {
    VSTGUI::CRect viewRect = getViewSize();
    if (viewRect.getWidth() <= 0 || viewRect.getHeight() <= 0) {
        return;
    }
    
    // VSTGUI draws child views in their parent's coordinate space (see
    // CViewContainer::drawRect), while our layout is 0-based. Translate the
    // context to this view's origin so local coordinates map correctly.
    VSTGUI::CDrawContext::Transform offsetTransform(
        *context, VSTGUI::CGraphicsTransform().translate(viewRect.left, viewRect.top));
    
    if (!layoutValid) {
        recalculateLayout();
    }
    
    VSTGUI::CRect localRect(0, 0, viewRect.getWidth(), viewRect.getHeight());
    
    // Draw background
    context->setFillColor(backgroundColor);
    context->drawRect(localRect, VSTGUI::kDrawFilled);
    
    // Draw main table (periods 1-7, groups 1-18)
    for (uint8_t z = 1; z <= 94; ++z) {
        const ElementData& element = getElementData(z);
        if (element.position.isFBlock) continue;
        
        VSTGUI::CRect cellRect = getCellRect(cachedLayout, element.position);
        bool selected = (z == selectedElement);
        bool hovered = (z == hoveredElement);
        bool focused = (z == focusedElement);
        
        drawCell(context, cellRect, element, selected, hovered);
        
        // Draw focus ring
        if (focused) {
            context->setFrameColor(focusColor);
            context->setLineWidth(2);
            context->drawRect(cellRect);
        }
    }
    
    // Draw f-block labels
    drawFBlockLabels(context);
    
    // Draw f-block elements (Lanthanides and Actinides)
    for (uint8_t z = 1; z <= 94; ++z) {
        const ElementData& element = getElementData(z);
        if (!element.position.isFBlock) continue;
        
        VSTGUI::CRect cellRect = getCellRect(cachedLayout, element.position);
        bool selected = (z == selectedElement);
        bool hovered = (z == hoveredElement);
        bool focused = (z == focusedElement);
        
        drawCell(context, cellRect, element, selected, hovered);
        
        // Draw focus ring
        if (focused) {
            context->setFrameColor(focusColor);
            context->setLineWidth(2);
            context->drawRect(cellRect);
        }
    }
}

VSTGUI::CMouseEventResult PeriodicTableView::onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    uint8_t element = hitTest(where);
    if (element > 0) {
        setSelectedElement(element);
        focusedElement = element;
        invalid();
        return VSTGUI::kMouseEventHandled;
    }
    return VSTGUI::kMouseEventNotHandled;
}

VSTGUI::CMouseEventResult PeriodicTableView::onMouseMoved(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    uint8_t element = hitTest(where);
    if (element != hoveredElement) {
        hoveredElement = element;
        invalid();
    }
    return VSTGUI::kMouseEventNotHandled;
}

VSTGUI::CMouseEventResult PeriodicTableView::onMouseExited(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    if (hoveredElement != 0) {
        hoveredElement = 0;
        invalid();
    }
    return VSTGUI::kMouseEventNotHandled;
}

int32_t PeriodicTableView::onKeyDown(VstKeyCode& keyCode) {
    uint8_t newElement = focusedElement;
    bool handled = false;
    
    switch (keyCode.virt) {
        case VKEY_LEFT:
            newElement = navigateLeft(focusedElement);
            handled = true;
            break;
        case VKEY_RIGHT:
            newElement = navigateRight(focusedElement);
            handled = true;
            break;
        case VKEY_UP:
            newElement = navigateUp(focusedElement);
            handled = true;
            break;
        case VKEY_DOWN:
            newElement = navigateDown(focusedElement);
            handled = true;
            break;
        case VKEY_HOME:
            newElement = navigateHome(focusedElement);
            handled = true;
            break;
        case VKEY_END:
            newElement = navigateEnd(focusedElement);
            handled = true;
            break;
        case VKEY_PAGEUP:
            newElement = navigatePageUp(focusedElement);
            handled = true;
            break;
        case VKEY_PAGEDOWN:
            newElement = navigatePageDown(focusedElement);
            handled = true;
            break;
        case VKEY_RETURN:
        case VKEY_SPACE:
            setSelectedElement(focusedElement);
            handled = true;
            break;
        default:
            handled = false;
    }
    
    if (handled && newElement != focusedElement) {
        focusedElement = newElement;
        // Ensure selected element follows focus for keyboard nav
        setSelectedElement(newElement);
        invalid();
        
        // Scroll to make focused element visible if needed
        // (implementation would scroll the view)
    }
    
    return handled;
}

void PeriodicTableView::setViewSize(const VSTGUI::CRect& rect, bool invalid) {
    VSTGUI::CRect newRect(rect);
    
    // Some parents reset children to a zero-size rect on open/close; keep the
    // last valid size instead of collapsing (and losing) the table.
    if (newRect.getWidth() <= 0 || newRect.getHeight() <= 0) {
        VSTGUI::CRect currentSize = getViewSize();
        if (currentSize.getWidth() > 0 && currentSize.getHeight() > 0) {
            return;
        }
        newRect = VSTGUI::CRect(0, 0, 1024, 768);
    }
    
    VSTGUI::CView::setViewSize(newRect, invalid);
    // The mouseable area is checked against positions in the parent's
    // coordinate space, so it must be the view rect itself - not a local
    // (0-based) rect.
    setMouseableArea(newRect);
    layoutValid = false;
    recalculateLayout();
}

void PeriodicTableView::setSelectedElement(uint8_t atomicNumber) {
    atomicNumber = std::clamp(atomicNumber, uint8_t(1), uint8_t(94));
    if (selectedElement != atomicNumber) {
        selectedElement = atomicNumber;
        focusedElement = atomicNumber;
        invalid();
    }
}

bool PeriodicTableView::jumpToPeriod(int period) {
    period = std::clamp(period, 1, 7);
    // Find first element in the period
    for (uint8_t z = 1; z <= 94; ++z) {
        const ElementData& element = getElementData(z);
        if (element.position.period == period && !element.position.isFBlock) {
            focusedElement = z;
            setSelectedElement(z);
            invalid();
            return true;
        }
    }
    return false;
}

void PeriodicTableView::takeFocus() {
    VSTGUI::CView::takeFocus();
    invalid(); // Redraw to show focus ring
}

void PeriodicTableView::looseFocus() {
    VSTGUI::CView::looseFocus();
    invalid(); // Redraw to hide focus ring
}

uint8_t PeriodicTableView::hitTest(const VSTGUI::CPoint& point) const {
    if (!layoutValid) {
        const_cast<PeriodicTableView*>(this)->recalculateLayout();
    }
    
    // Mouse events are delivered in the parent's coordinate space (VSTGUI
    // only offsets by each container's origin), while the cell rects are
    // local to this view. Convert before testing.
    VSTGUI::CRect viewRect = getViewSize();
    VSTGUI::CPoint localPoint(point.x - viewRect.left, point.y - viewRect.top);
    
    // Main table
    for (uint8_t z = 1; z <= 94; ++z) {
        const ElementData& element = getElementData(z);
        if (element.position.isFBlock) continue;
        
        VSTGUI::CRect cellRect = getCellRect(cachedLayout, element.position);
        if (cellRect.pointInside(localPoint)) {
            return z;
        }
    }
    
    // f-block
    for (uint8_t z = 1; z <= 94; ++z) {
        const ElementData& element = getElementData(z);
        if (!element.position.isFBlock) continue;
        
        VSTGUI::CRect cellRect = getCellRect(cachedLayout, element.position);
        if (cellRect.pointInside(localPoint)) {
            return z;
        }
    }
    
    return 0;
}

void PeriodicTableView::recalculateLayout() {
    cachedLayout = calculateLayout();
    layoutValid = true;
}

PeriodicTableView::LayoutMetrics PeriodicTableView::calculateLayout() const {
    LayoutMetrics metrics;
    VSTGUI::CRect bounds = getViewSize();
    
    int32_t width = static_cast<int32_t>(bounds.getWidth());
    int32_t height = static_cast<int32_t>(bounds.getHeight());
    if (width <= 0 || height <= 0) {
        width = 1024;
        height = 768;
    }
    
    const int32_t padding = 20;
    const int32_t numRows = 9;  // 7 main periods + 2 f-block rows
    const int32_t minCellSize = 24;
    const int32_t maxCellSize = 64;
    
    // Fit cells to both dimensions; the f-block gap is half a cell,
    // so the table needs 9.5 cells of height.
    int32_t cellByWidth = (width - 2 * padding) / 18;
    int32_t cellByHeight = (2 * (height - 2 * padding)) / (2 * numRows + 1);
    metrics.cellSize = std::max(minCellSize, std::min(maxCellSize, std::min(cellByWidth, cellByHeight)));
    
    int32_t gap = std::max(12, metrics.cellSize / 2);
    int32_t tableWidth = 18 * metrics.cellSize;
    int32_t tableHeight = numRows * metrics.cellSize + gap;
    
    // Center the table in the view so leftover space is balanced
    // instead of collecting at the bottom.
    metrics.left = std::max(0, (width - tableWidth) / 2);
    metrics.top = std::max(0, (height - tableHeight) / 2);
    
    // f-block position
    metrics.fBlockTop = metrics.top + 7 * metrics.cellSize + gap;
    metrics.fBlockLeft = metrics.left + 2 * metrics.cellSize;
    
    return metrics;
}

VSTGUI::CRect PeriodicTableView::getCellRect(const LayoutMetrics& metrics, const ElementPosition& pos) const {
    int32_t pad = 2;
    
    if (pos.isFBlock) {
        return VSTGUI::CRect(
            metrics.fBlockLeft + pos.fBlockCol * metrics.cellSize + pad,
            metrics.fBlockTop + pos.fBlockRow * metrics.cellSize + pad,
            metrics.fBlockLeft + (pos.fBlockCol + 1) * metrics.cellSize - pad,
            metrics.fBlockTop + (pos.fBlockRow + 1) * metrics.cellSize - pad
        );
    } else {
        return VSTGUI::CRect(
            metrics.left + (pos.group - 1) * metrics.cellSize + pad,
            metrics.top + (pos.period - 1) * metrics.cellSize + pad,
            metrics.left + pos.group * metrics.cellSize - pad,
            metrics.top + pos.period * metrics.cellSize - pad
        );
    }
}

void PeriodicTableView::drawCell(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect, const ElementData& element, bool selected, bool hovered) {
    VSTGUI::CColor fillColor = getCategoryColor(element.category);
    
    if (selected) {
        fillColor = VSTGUI::CColor(0xFF, 0xFF, 0xFF, 0xFF); // White for selected
    } else if (hovered) {
        // Lighter version for hover
        fillColor = VSTGUI::CColor(
            std::min(255, fillColor.red + 40),
            std::min(255, fillColor.green + 40),
            std::min(255, fillColor.blue + 40),
            0xFF
        );
    }
    
    // Draw cell background
    context->setFillColor(fillColor);
    context->drawRect(rect, VSTGUI::kDrawFilled);
    
    // Draw border for selected
    if (selected) {
        context->setFrameColor(VSTGUI::CColor(0x1E, 0x1E, 0x1E, 0xFF));
        context->setLineWidth(2);
        context->drawRect(rect);
    }
    
    // Draw element symbol
    drawElementSymbol(context, rect, element, selected);
    
    // Draw atomic number
    drawAtomicNumber(context, rect, element.atomicNumber, selected);
    
    // Draw Hydrogen dual-mode indicator (alkali/halogen toggle)
    if (element.atomicNumber == 1) {
        drawHydrogenDualModeIndicator(context, rect, selected);
    }
}

void PeriodicTableView::drawHydrogenDualModeIndicator(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect, bool selected) {
    // Small indicator in bottom-right corner: "A/H" for Alkali/Halogen
    VSTGUI::CColor indicatorColor = selected ? VSTGUI::CColor(0x1E, 0x1E, 0x1E, 0xFF) : VSTGUI::CColor(0xFF, 0xD7, 0x00, 0xFF); // Gold for visibility
    VSTGUI::CColor bgColor = selected ? VSTGUI::CColor(0xFF, 0xD7, 0x00, 0xCC) : VSTGUI::CColor(0x1E, 0x1E, 0x1E, 0xCC); // Gold bg or dark bg
    
    int indicatorSize = 14;
    VSTGUI::CRect indicatorRect(
        rect.right - indicatorSize - 2,
        rect.bottom - indicatorSize - 2,
        rect.right - 2,
        rect.bottom - 2
    );
    
    // Draw background circle
    context->setFillColor(bgColor);
    context->drawEllipse(indicatorRect, VSTGUI::kDrawFilled);
    
    // Draw border
    context->setFrameColor(indicatorColor);
    context->setLineWidth(1);
    context->drawEllipse(indicatorRect, VSTGUI::kDrawStroked);
    
    // Draw "A/H" text
    context->setFont(numberFont);
    context->setFontColor(indicatorColor);
    VSTGUI::UTF8String ahText("A/H");
    context->drawString(ahText, indicatorRect, VSTGUI::CHoriTxtAlign::kCenterText);
}

void PeriodicTableView::drawElementSymbol(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect, const ElementData& element, bool selected) {
    context->setFont(symbolFont);
    context->setFontColor(selected ? textColorSelected : textColorNormal);
    
    VSTGUI::UTF8String symbol(element.symbol);
    VSTGUI::CRect textRect = rect;
    context->drawString(symbol, textRect, VSTGUI::CHoriTxtAlign::kCenterText);
}

void PeriodicTableView::drawAtomicNumber(VSTGUI::CDrawContext* context, const VSTGUI::CRect& rect, uint8_t atomicNumber, bool selected) {
    context->setFont(numberFont);
    context->setFontColor(selected ? VSTGUI::CColor(0x14, 0x14, 0x14, 0xFF) : VSTGUI::CColor(0x19, 0x19, 0x1E, 0xFF));
    
    char numStr[4];
    snprintf(numStr, sizeof(numStr), "%d", atomicNumber);
    VSTGUI::UTF8String numStrObj(numStr);
    
    VSTGUI::CRect numRect(
        rect.left + 3,
        rect.top + 1,
        rect.right - 2,
        rect.top + 14
    );
    context->drawString(numStrObj, numRect, VSTGUI::CHoriTxtAlign::kLeftText);
}

void PeriodicTableView::drawFBlockLabels(VSTGUI::CDrawContext* context) {
    context->setFont(labelFont);
    context->setFontColor(VSTGUI::CColor(0xB4, 0xB4, 0xBE, 0xFF));
    
    // Lanthanides label
    VSTGUI::UTF8String lan("Lanthanides");
    VSTGUI::CRect lanRect(
        cachedLayout.left,
        cachedLayout.fBlockTop,
        cachedLayout.left + 2 * cachedLayout.cellSize - 4,
        cachedLayout.fBlockTop + cachedLayout.cellSize
    );
    context->drawString(lan, lanRect, VSTGUI::CHoriTxtAlign::kLeftText);
    
    // Actinides label
    VSTGUI::UTF8String act("Actinides");
    VSTGUI::CRect actRect(
        cachedLayout.left,
        cachedLayout.fBlockTop + cachedLayout.cellSize,
        cachedLayout.left + 2 * cachedLayout.cellSize - 4,
        cachedLayout.fBlockTop + 2 * cachedLayout.cellSize
    );
    context->drawString(act, actRect, VSTGUI::CHoriTxtAlign::kLeftText);
}

const ElementData& PeriodicTableView::getElementData(uint8_t atomicNumber) {
    if (atomicNumber >= 1 && atomicNumber <= 94) {
        return elementDataArray[atomicNumber];
    }
    return elementDataArray[0];
}

ElementPosition PeriodicTableView::calculatePosition(uint8_t atomicNumber) {
    // Simplified position calculation - in reality this would be more complex
    // This matches the Rust implementation in PeriodicTableLayout
    ElementPosition pos;
    
    if (atomicNumber == 1) { pos.group = 1; pos.period = 1; }
    else if (atomicNumber == 2) { pos.group = 18; pos.period = 1; }
    else if (atomicNumber >= 3 && atomicNumber <= 10) { pos.group = atomicNumber - 2; pos.period = 2; }
    else if (atomicNumber >= 11 && atomicNumber <= 18) { pos.group = atomicNumber - 10; pos.period = 3; }
    else if (atomicNumber >= 19 && atomicNumber <= 36) { pos.group = atomicNumber - 18; pos.period = 4; }
    else if (atomicNumber >= 37 && atomicNumber <= 54) { pos.group = atomicNumber - 36; pos.period = 5; }
    else if (atomicNumber >= 55 && atomicNumber <= 86) { 
        if (atomicNumber >= 57 && atomicNumber <= 71) {
            pos.isFBlock = true;
            pos.fBlockRow = 0;
            pos.fBlockCol = atomicNumber - 57;
            pos.group = 3;
            pos.period = 6;
        } else if (atomicNumber >= 72 && atomicNumber <= 86) {
            pos.group = atomicNumber - 54;
            pos.period = 6;
        } else {
            pos.group = atomicNumber - 54;
            pos.period = 6;
        }
    }
    else if (atomicNumber >= 87 && atomicNumber <= 94) { 
        if (atomicNumber >= 89 && atomicNumber <= 94) {
            pos.isFBlock = true;
            pos.fBlockRow = 1;
            pos.fBlockCol = atomicNumber - 89;
            pos.group = 3;
            pos.period = 7;
        } else {
            pos.group = atomicNumber - 86;
            pos.period = 7;
        }
    }
    
    return pos;
}

ElementCategory PeriodicTableView::getCategory(uint8_t atomicNumber) {
    return getElementData(atomicNumber).category;
}

VSTGUI::CColor PeriodicTableView::getCategoryColor(ElementCategory category) {
    switch (category) {
        case ElementCategory::AlkaliMetal:        return VSTGUI::CColor(0xF4, 0x62, 0x62, 0xFF); // Red
        case ElementCategory::AlkalineEarthMetal: return VSTGUI::CColor(0xFF, 0xB4, 0x50, 0xFF); // Orange
        case ElementCategory::TransitionMetal:    return VSTGUI::CColor(0x5A, 0xAA, 0xFF, 0xFF); // Blue
        case ElementCategory::PostTransitionMetal: return VSTGUI::CColor(0x78, 0xC8, 0xAA, 0xFF); // Teal
        case ElementCategory::Metalloid:          return VSTGUI::CColor(0xB4, 0x8C, 0xFF, 0xFF); // Purple
        case ElementCategory::Nonmetal:           return VSTGUI::CColor(0x78, 0xDC, 0x78, 0xFF); // Green
        case ElementCategory::Halogen:            return VSTGUI::CColor(0xFF, 0xA0, 0x50, 0xFF); // Orange-red
        case ElementCategory::NobleGas:           return VSTGUI::CColor(0xFF, 0x8C, 0xDC, 0xFF); // Pink
        case ElementCategory::Lanthanide:         return VSTGUI::CColor(0xFF, 0xD2, 0x5A, 0xFF); // Gold
        case ElementCategory::Actinide:           return VSTGUI::CColor(0xFF, 0x78, 0x8C, 0xFF); // Rose
    }
    return VSTGUI::CColor(0x80, 0x80, 0x80, 0xFF);
}

// Keyboard navigation helpers
uint8_t PeriodicTableView::navigateLeft(uint8_t current) const {
    if (current <= 1) return 94;
    
    const ElementData& elem = getElementData(current);
    if (elem.position.isFBlock) {
        // In f-block, navigate within row
        int col = elem.position.fBlockCol;
        if (col > 0) {
            // Find element in same row, previous column
            for (uint8_t z = 1; z <= 94; ++z) {
                const ElementData& e = getElementData(z);
                if (e.position.isFBlock && e.position.fBlockRow == elem.position.fBlockRow && e.position.fBlockCol == col - 1) {
                    return z;
                }
            }
        }
        // Wrap to end of row
        for (uint8_t z = 94; z >= 1; --z) {
            const ElementData& e = getElementData(z);
            if (e.position.isFBlock && e.position.fBlockRow == elem.position.fBlockRow) {
                return z;
            }
        }
        return current;
    }
    
    // Main table: wrap within period
    int group = elem.position.group;
    int period = elem.position.period;
    if (group > 1) {
        // Find element in same period, previous group
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (!e.position.isFBlock && e.position.period == period && e.position.group == group - 1) {
                return z;
            }
        }
    }
    // Wrap to end of period (group 18)
    for (uint8_t z = 94; z >= 1; --z) {
        const ElementData& e = getElementData(z);
        if (!e.position.isFBlock && e.position.period == period && e.position.group == 18) {
            return z;
        }
    }
    return current;
}

uint8_t PeriodicTableView::navigateRight(uint8_t current) const {
    if (current >= 94) return 1;
    
    const ElementData& elem = getElementData(current);
    if (elem.position.isFBlock) {
        int col = elem.position.fBlockCol;
        // Find element in same row, next column
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (e.position.isFBlock && e.position.fBlockRow == elem.position.fBlockRow && e.position.fBlockCol == col + 1) {
                return z;
            }
        }
        // Wrap to start of row
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (e.position.isFBlock && e.position.fBlockRow == elem.position.fBlockRow) {
                return z;
            }
        }
        return current;
    }
    
    // Main table: wrap within period
    int group = elem.position.group;
    int period = elem.position.period;
    if (group < 18) {
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (!e.position.isFBlock && e.position.period == period && e.position.group == group + 1) {
                return z;
            }
        }
    }
    // Wrap to start of period (group 1)
    for (uint8_t z = 1; z <= 94; ++z) {
        const ElementData& e = getElementData(z);
        if (!e.position.isFBlock && e.position.period == period && e.position.group == 1) {
            return z;
        }
    }
    return current;
}

uint8_t PeriodicTableView::navigateUp(uint8_t current) const {
    const ElementData& elem = getElementData(current);
    if (elem.position.isFBlock) {
        // Move from f-block to main table (group 3)
        int period = elem.position.period;
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (!e.position.isFBlock && e.position.period == period && e.position.group == 3) {
                return z;
            }
        }
        return current;
    }
    
    // Move up one period, same group
    int group = elem.position.group;
    int period = elem.position.period;
    if (period > 1) {
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (!e.position.isFBlock && e.position.period == period - 1 && e.position.group == group) {
                return z;
            }
        }
    }
    // Wrap to bottom (period 7)
    for (uint8_t z = 94; z >= 1; --z) {
        const ElementData& e = getElementData(z);
        if (!e.position.isFBlock && e.position.period == 7 && e.position.group == group) {
            return z;
        }
    }
    return current;
}

uint8_t PeriodicTableView::navigateDown(uint8_t current) const {
    const ElementData& elem = getElementData(current);
    if (elem.position.isFBlock) return current; // Can't go down from f-block
    
    int group = elem.position.group;
    int period = elem.position.period;
    if (period < 7) {
        // Check if next period has this group
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (!e.position.isFBlock && e.position.period == period + 1 && e.position.group == group) {
                return z;
            }
        }
    }
    // Wrap to top (period 1 or 2)
    for (uint8_t z = 1; z <= 94; ++z) {
        const ElementData& e = getElementData(z);
        if (!e.position.isFBlock && e.position.group == group) {
            return z;
        }
    }
    return current;
}

uint8_t PeriodicTableView::navigateHome(uint8_t current) const {
    const ElementData& elem = getElementData(current);
    if (elem.position.isFBlock) return current;
    
    int period = elem.position.period;
    for (uint8_t z = 1; z <= 94; ++z) {
        const ElementData& e = getElementData(z);
        if (!e.position.isFBlock && e.position.period == period && e.position.group == 1) {
            return z;
        }
    }
    return current;
}

uint8_t PeriodicTableView::navigateEnd(uint8_t current) const {
    const ElementData& elem = getElementData(current);
    if (elem.position.isFBlock) return current;
    
    int period = elem.position.period;
    for (uint8_t z = 94; z >= 1; --z) {
        const ElementData& e = getElementData(z);
        if (!e.position.isFBlock && e.position.period == period && e.position.group == 18) {
            return z;
        }
    }
    return current;
}

uint8_t PeriodicTableView::navigatePageUp(uint8_t current) const {
    const ElementData& elem = getElementData(current);
    if (elem.position.isFBlock) return current;
    
    int group = elem.position.group;
    int period = elem.position.period;
    if (period > 1) {
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (!e.position.isFBlock && e.position.period == period - 1 && e.position.group == group) {
                return z;
            }
        }
    }
    return current;
}

uint8_t PeriodicTableView::navigatePageDown(uint8_t current) const {
    const ElementData& elem = getElementData(current);
    if (elem.position.isFBlock) return current;
    
    int group = elem.position.group;
    int period = elem.position.period;
    if (period < 7) {
        for (uint8_t z = 1; z <= 94; ++z) {
            const ElementData& e = getElementData(z);
            if (!e.position.isFBlock && e.position.period == period + 1 && e.position.group == group) {
                return z;
            }
        }
    }
    return current;
}

} // namespace PeriodicInstruments

