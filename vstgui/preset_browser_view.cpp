//
// Preset Browser View Implementation
//

#include "preset_browser_view.h"

namespace PeriodicInstruments {

// List control row implementation
class PresetListRow : public VSTGUI::CRowView {
public:
    PresetListRow(const PresetEntry& entry, const VSTGUI::CRect& size, 
                  const VSTGUI::CColor& bgColor, const VSTGUI::CColor& textColor,
                  VSTGUI::CFontRef font, VSTGUI::CFontRef smallFont)
        : VSTGUI::CRowView(size), entry(entry), bgColor(bgColor), textColor(textColor),
          font(font), smallFont(smallFont) {
        setBackgroundColor(bgColor);
        createLabels();
    }
    
    void draw(VSTGUI::CDrawContext* context) override {
        // Draw background
        VSTGUI::CRect viewSize = getViewSize();
        context->setFillColor(bgColor);
        context->drawRect(viewSize, VSTGUI::kDrawFilled);
        
        // Draw separator line
        context->setFrameColor(VSTGUI::CColor(0x2A, 0x2A, 0x30, 0xFF));
        context->drawLine(VSTGUI::CPoint(viewSize.left, viewSize.bottom - 1),
                         VSTGUI::CPoint(viewSize.right, viewSize.bottom - 1));
        
        VSTGUI::CRowView::draw(context);
    }
    
private:
    void createLabels() {
        VSTGUI::CRect viewSize = getViewSize();
        int32_t padding = 12;
        int32_t currentX = padding;
        int32_t labelHeight = 22;
        int32_t yOffset = (viewSize.getHeight() - labelHeight) / 2;
        
        // Factory/User indicator
        VSTGUI::CColor indicatorColor = entry.isFactory ? 
            VSTGUI::CColor(0x00, 0x7A, 0xCC, 0xFF) : VSTGUI::CColor(0xCC, 0x7A, 0x00, 0xFF);
        std::string indicator = entry.isFactory ? "●" : "◆";
        auto indicatorLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(currentX, yOffset, currentX + 20, yOffset + labelHeight), 
            VSTGUI::UTF8String(indicator));
        indicatorLabel->setFont(font);
        indicatorLabel->setFontColor(indicatorColor);
        indicatorLabel->setHoriAlign(VSTGUI::kCenterText);
        addView(indicatorLabel);
        currentX += 24;
        
        // Element symbol + atomic number
        std::string symbolText = std::to_string(entry.atomicNumber) + " " + entry.elementSymbol;
        auto symbolLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(currentX, yOffset, currentX + 50, yOffset + labelHeight),
            VSTGUI::UTF8String(symbolText));
        symbolLabel->setFont(font);
        symbolLabel->setFontColor(textColor);
        symbolLabel->setHoriAlign(VSTGUI::kLeftText);
        addView(symbolLabel);
        currentX += 60;
        
        // Preset name
        auto nameLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(currentX, yOffset, currentX + 200, yOffset + labelHeight),
            VSTGUI::UTF8String(entry.name));
        nameLabel->setFont(font);
        nameLabel->setFontColor(textColor);
        nameLabel->setHoriAlign(VSTGUI::kLeftText);
        addView(nameLabel);
        currentX += 210;
        
        // Element name
        auto elemNameLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(currentX, yOffset, currentX + 120, yOffset + labelHeight),
            VSTGUI::UTF8String(entry.elementName));
        elemNameLabel->setFont(smallFont);
        elemNameLabel->setFontColor(secondaryTextColor);
        elemNameLabel->setHoriAlign(VSTGUI::kLeftText);
        addView(elemNameLabel);
        currentX += 130;
        
        // Category
        auto catLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(currentX, yOffset, currentX + 150, yOffset + labelHeight),
            VSTGUI::UTF8String(getCategoryName()));
        catLabel->setFont(smallFont);
        catLabel->setFontColor(secondaryTextColor);
        catLabel->setHoriAlign(VSTGUI::kLeftText);
        addView(catLabel);
        currentX += 160;
        
        // Author
        if (!entry.author.empty()) {
            auto authorLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(currentX, yOffset, currentX + 120, yOffset + labelHeight),
                VSTGUI::UTF8String(entry.author));
            authorLabel->setFont(smallFont);
            authorLabel->setFontColor(VSTGUI::CColor(0x88, 0x88, 0x99, 0xFF));
            authorLabel->setHoriAlign(VSTGUI::kLeftText);
            addView(authorLabel);
        }
    }
    
    std::string getCategoryName() const {
        static const char* names[] = {
            "Alkali Metals", "Alkaline Earth", "Transition", "Post-Transition",
            "Metalloids", "Nonmetals", "Halogens", "Noble Gases",
            "Lanthanides", "Actinides"
        };
        if (entry.atomicNumber >= 1 && entry.atomicNumber <= 94) {
            // This is simplified - in reality we'd use the category from entry
            return "Category";
        }
        return "Unknown";
    }
    
    const PresetEntry& entry;
    VSTGUI::CColor bgColor;
    VSTGUI::CColor textColor;
    VSTGUI::CFontRef font;
    VSTGUI::CFontRef smallFont;
};

// Custom list control that uses our row view
class PresetListControl : public VSTGUI::CListControl {
public:
    PresetListControl(const VSTGUI::CRect& size, PresetBrowserView* browser)
        : VSTGUI::CListControl(size), browser(browser) {
        setStyle(VSTGUI::kListControlNoColumnHeaders | VSTGUI::kListControlSingleSelection);
        setRowHeight(PresetBrowserView::ROW_HEIGHT);
        setAutosizeFlags(VSTGUI::kAutosizeAll);
    }
    
    int32_t getNumberOfRows() override {
        return browser ? static_cast<int32_t>(browser->filteredPresets.size()) : 0;
    }
    
    VSTGUI::CView* createRow(int32_t row, int32_t column, const VSTGUI::CRect& size) override {
        if (!browser || row < 0 || row >= static_cast<int32_t>(browser->filteredPresets.size()))
            return nullptr;
            
        const auto& entry = browser->filteredPresets[row];
        bool isSelected = (row == browser->selectedIndex);
        VSTGUI::CColor rowBg = isSelected ? browser->selectionColor : 
            (entry.isFactory ? browser->factoryRowColor : browser->userRowColor);
        VSTGUI::CColor rowText = isSelected ? VSTGUI::CColor(0xFF, 0xFF, 0xFF, 0xFF) : browser->textColor;
        
        return new PresetListRow(entry, size, rowBg, rowText, browser->labelFont, browser->smallFont);
    }
    
    void valueChanged() override {
        if (browser) {
            browser->selectIndex(getSelectedRow());
        }
    }
    
    VSTGUI::CMouseEventResult onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) override {
        auto result = VSTGUI::CListControl::onMouseDown(where, buttons);
        
        // Check for double-click
        if (buttons.isDoubleClick() && browser) {
            browser->loadSelectedPreset();
        }
        
        return result;
    }
    
private:
    PresetBrowserView* browser = nullptr;
};

PresetBrowserView::PresetBrowserView(const VSTGUI::CRect& size, IPresetBrowserDelegate* delegate)
    : VSTGUI::CViewContainer(size), delegate(delegate) {
    
    setBackgroundColor(backgroundColor);
    setMouseEnabled(true);
    setMouseableArea(size);
    
    createUI();
    layoutUI();
}

PresetBrowserView::~PresetBrowserView() {
    if (searchDebounceTimer) {
        searchDebounceTimer->stop();
        searchDebounceTimer->forget();
    }
}

void PresetBrowserView::createUI() {
    VSTGUI::CRect viewSize = getViewSize();
    int32_t margin = 16;
    int32_t currentY = margin;
    
    // Title
    auto titleLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, 300, currentY + 36),
        VSTGUI::UTF8String("Preset Browser"));
    titleLabel->setFont(VSTGUI::kNormalFontVeryBig);
    titleLabel->setFontColor(textColor);
    addView(titleLabel);
    currentY += 44;
    
    // Search bar
    createSearchBar();
    currentY += SEARCH_BAR_HEIGHT + 8;
    
    // Filter bar
    createFilterBar();
    currentY += FILTER_BAR_HEIGHT + 8;
    
    // Result count
    resultCountLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, 300, currentY + 20),
        VSTGUI::UTF8String("94 presets"));
    resultCountLabel->setFont(smallFont);
    resultCountLabel->setFontColor(secondaryTextColor);
    addView(resultCountLabel);
    currentY += 24;
    
    // Preset list
    createPresetList();
    
    // Save dialog (initially hidden)
    createSaveDialog();
    saveDialog->setVisible(false);
}

void PresetBrowserView::createSearchBar() {
    int32_t margin = 16;
    int32_t y = margin + 44;
    int32_t width = getViewSize().getWidth() - 2 * margin;
    
    // Search field
    searchField = new VSTGUI::CTextEdit(VSTGUI::CRect(margin, y, margin + width - 120, y + 36));
    searchField->setFont(labelFont);
    searchField->setFontColor(textColor);
    searchField->setBackColor(panelColor);
    searchField->setFrameColor(borderColor);
    searchField->setPlaceholderString(VSTGUI::UTF8String("Search presets... (name, symbol, author, tags)"));
    searchField->setListener(this);
    searchField->setTag(1000);
    addView(searchField);
    
    // Clear button
    auto clearButton = new VSTGUI::CTextButton(VSTGUI::CRect(margin + width - 110, y, margin + width - 10, y + 36),
        VSTGUI::UTF8String("Clear"));
    clearButton->setFont(labelFont);
    clearButton->setListener(this);
    clearButton->setTag(1001);
    addView(clearButton);
}

void PresetBrowserView::createFilterBar() {
    int32_t margin = 16;
    int32_t y = margin + 44 + SEARCH_BAR_HEIGHT + 8;
    int32_t width = getViewSize().getWidth() - 2 * margin;
    int32_t dropdownWidth = 140;
    int32_t spacing = 8;
    int32_t currentX = margin;
    
    // Group filter
    groupFilterMenu = new VSTGUI::COptionMenu(VSTGUI::CRect(currentX, y, currentX + dropdownWidth, y + 36));
    groupFilterMenu->setFont(labelFont);
    groupFilterMenu->setFontColor(textColor);
    groupFilterMenu->setBackColor(panelColor);
    groupFilterMenu->setFrameColor(borderColor);
    groupFilterMenu->setListener(this);
    groupFilterMenu->setTag(2000);
    groupFilterMenu->addEntry(0, VSTGUI::UTF8String("All Groups"));
    for (int g = 1; g <= 18; ++g) {
        groupFilterMenu->addEntry(g, VSTGUI::UTF8String(std::to_string(g).c_str()));
    }
    addView(groupFilterMenu);
    currentX += dropdownWidth + spacing;
    
    // Period filter
    periodFilterMenu = new VSTGUI::COptionMenu(VSTGUI::CRect(currentX, y, currentX + dropdownWidth, y + 36));
    periodFilterMenu->setFont(labelFont);
    periodFilterMenu->setFontColor(textColor);
    periodFilterMenu->setBackColor(panelColor);
    periodFilterMenu->setFrameColor(borderColor);
    periodFilterMenu->setListener(this);
    periodFilterMenu->setTag(2001);
    periodFilterMenu->addEntry(0, VSTGUI::UTF8String("All Periods"));
    for (int p = 1; p <= 7; ++p) {
        periodFilterMenu->addEntry(p, VSTGUI::UTF8String(std::to_string(p).c_str()));
    }
    addView(periodFilterMenu);
    currentX += dropdownWidth + spacing;
    
    // Block filter
    blockFilterMenu = new VSTGUI::COptionMenu(VSTGUI::CRect(currentX, y, currentX + dropdownWidth, y + 36));
    blockFilterMenu->setFont(labelFont);
    blockFilterMenu->setFontColor(textColor);
    blockFilterMenu->setBackColor(panelColor);
    blockFilterMenu->setFrameColor(borderColor);
    blockFilterMenu->setListener(this);
    blockFilterMenu->setTag(2002);
    blockFilterMenu->addEntry(0, VSTGUI::UTF8String("All Blocks"));
    blockFilterMenu->addEntry('s', VSTGUI::UTF8String("s-block"));
    blockFilterMenu->addEntry('p', VSTGUI::UTF8String("p-block"));
    blockFilterMenu->addEntry('d', VSTGUI::UTF8String("d-block"));
    blockFilterMenu->addEntry('f', VSTGUI::UTF8String("f-block"));
    addView(blockFilterMenu);
    currentX += dropdownWidth + spacing;
    
    // Category filter
    categoryFilterMenu = new VSTGUI::COptionMenu(VSTGUI::CRect(currentX, y, currentX + dropdownWidth + 40, y + 36));
    categoryFilterMenu->setFont(labelFont);
    categoryFilterMenu->setFontColor(textColor);
    categoryFilterMenu->setBackColor(panelColor);
    categoryFilterMenu->setFrameColor(borderColor);
    categoryFilterMenu->setListener(this);
    categoryFilterMenu->setTag(2003);
    categoryFilterMenu->addEntry(-1, VSTGUI::UTF8String("All Categories"));
    static const char* catNames[] = {
        "Alkali Metals", "Alkaline Earth", "Transition Metals", "Post-Transition",
        "Metalloids", "Nonmetals", "Halogens", "Noble Gases",
        "Lanthanides", "Actinides"
    };
    for (int c = 0; c < 10; ++c) {
        categoryFilterMenu->addEntry(c, VSTGUI::UTF8String(catNames[c]));
    }
    addView(categoryFilterMenu);
    currentX += dropdownWidth + 40 + spacing;
    
    // Type filter (Factory/User/All)
    typeFilterMenu = new VSTGUI::COptionMenu(VSTGUI::CRect(currentX, y, currentX + dropdownWidth, y + 36));
    typeFilterMenu->setFont(labelFont);
    typeFilterMenu->setFontColor(textColor);
    typeFilterMenu->setBackColor(panelColor);
    typeFilterMenu->setFrameColor(borderColor);
    typeFilterMenu->setListener(this);
    typeFilterMenu->setTag(2004);
    typeFilterMenu->addEntry(0, VSTGUI::UTF8String("All Types"));
    typeFilterMenu->addEntry(1, VSTGUI::UTF8String("Factory"));
    typeFilterMenu->addEntry(2, VSTGUI::UTF8String("User"));
    addView(typeFilterMenu);
}

void PresetBrowserView::createPresetList() {
    int32_t margin = 16;
    int32_t y = margin + 44 + SEARCH_BAR_HEIGHT + 8 + FILTER_BAR_HEIGHT + 8 + 24;
    int32_t width = getViewSize().getWidth() - 2 * margin;
    int32_t height = getViewSize().getHeight() - y - margin - SAVE_DIALOG_HEIGHT - 20;
    
    presetList = new PresetListControl(VSTGUI::CRect(margin, y, margin + width, y + height), this);
    presetList->setAutosizeFlags(VSTGUI::kAutosizeAll);
    presetList->setFrameColor(borderColor);
    presetList->setBackgroundColor(backgroundColor);
    presetList->setRowHeight(ROW_HEIGHT);
    addView(presetList);
}

void PresetBrowserView::createSaveDialog() {
    int32_t viewWidth = getViewSize().getWidth();
    int32_t viewHeight = getViewSize().getHeight();
    int32_t x = (viewWidth - SAVE_DIALOG_WIDTH) / 2;
    int32_t y = (viewHeight - SAVE_DIALOG_HEIGHT) / 2;
    
    saveDialog = new VSTGUI::CViewContainer(VSTGUI::CRect(x, y, x + SAVE_DIALOG_WIDTH, y + SAVE_DIALOG_HEIGHT));
    saveDialog->setBackgroundColor(VSTGUI::CColor(0x1A, 0x1A, 0x20, 0xE0)); // Semi-transparent
    saveDialog->setFrameColor(accentColor);
    saveDialog->setMouseEnabled(true);
    saveDialog->setMouseableArea(saveDialog->getViewSize());
    addView(saveDialog);
    
    int32_t margin = 20;
    int32_t currentY = margin;
    int32_t fieldWidth = SAVE_DIALOG_WIDTH - 2 * margin;
    int32_t fieldHeight = 32;
    int32_t labelHeight = 20;
    int32_t spacing = 8;
    
    // Title
    auto titleLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, margin + fieldWidth, currentY + labelHeight),
        VSTGUI::UTF8String("Save Preset"));
    titleLabel->setFont(titleFont);
    titleLabel->setFontColor(textColor);
    saveDialog->addView(titleLabel);
    currentY += labelHeight + spacing;
    
    // Name field (required)
    auto nameLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, margin + fieldWidth, currentY + labelHeight),
        VSTGUI::UTF8String("Name *"));
    nameLabel->setFont(labelFont);
    nameLabel->setFontColor(textColor);
    saveDialog->addView(nameLabel);
    currentY += labelHeight + 4;
    
    saveNameField = new VSTGUI::CTextEdit(VSTGUI::CRect(margin, currentY, margin + fieldWidth, currentY + fieldHeight));
    saveNameField->setFont(labelFont);
    saveNameField->setFontColor(textColor);
    saveNameField->setBackColor(panelColor);
    saveNameField->setFrameColor(borderColor);
    saveNameField->setPlaceholderString(VSTGUI::UTF8String("Enter preset name"));
    saveDialog->addView(saveNameField);
    currentY += fieldHeight + spacing;
    
    // Author field (optional)
    auto authorLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, margin + fieldWidth, currentY + labelHeight),
        VSTGUI::UTF8String("Author (optional)"));
    authorLabel->setFont(labelFont);
    authorLabel->setFontColor(secondaryTextColor);
    saveDialog->addView(authorLabel);
    currentY += labelHeight + 4;
    
    saveAuthorField = new VSTGUI::CTextEdit(VSTGUI::CRect(margin, currentY, margin + fieldWidth, currentY + fieldHeight));
    saveAuthorField->setFont(labelFont);
    saveAuthorField->setFontColor(textColor);
    saveAuthorField->setBackColor(panelColor);
    saveAuthorField->setFrameColor(borderColor);
    saveAuthorField->setPlaceholderString(VSTGUI::UTF8String("Your name"));
    saveDialog->addView(saveAuthorField);
    currentY += fieldHeight + spacing;
    
    // Tags field (optional)
    auto tagsLabel = new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, margin + fieldWidth, currentY + labelHeight),
        VSTGUI::UTF8String("Tags (optional, comma-separated)"));
    tagsLabel->setFont(labelFont);
    tagsLabel->setFontColor(secondaryTextColor);
    saveDialog->addView(tagsLabel);
    currentY += labelHeight + 4;
    
    saveTagsField = new VSTGUI::CTextEdit(VSTGUI::CRect(margin, currentY, margin + fieldWidth, currentY + fieldHeight));
    saveTagsField->setFont(labelFont);
    saveTagsField->setFontColor(textColor);
    saveTagsField->setBackColor(panelColor);
    saveTagsField->setFrameColor(borderColor);
    saveTagsField->setPlaceholderString(VSTGUI::UTF8String("pad, ambient, lead..."));
    saveDialog->addView(saveTagsField);
    currentY += fieldHeight + spacing + 8;
    
    // Buttons
    int32_t buttonWidth = (fieldWidth - 12) / 2;
    auto cancelButton = new VSTGUI::CTextButton(VSTGUI::CRect(margin, currentY, margin + buttonWidth, currentY + 36),
        VSTGUI::UTF8String("Cancel"));
    cancelButton->setFont(labelFont);
    cancelButton->setListener(this);
    cancelButton->setTag(3000);
    saveDialog->addView(cancelButton);
    
    auto okButton = new VSTGUI::CTextButton(VSTGUI::CRect(margin + buttonWidth + 12, currentY, margin + fieldWidth, currentY + 36),
        VSTGUI::UTF8String("Save"));
    okButton->setFont(labelFont);
    okButton->setListener(this);
    okButton->setTag(3001);
    saveDialog->addView(okButton);
}

void PresetBrowserView::layoutUI() {
    // Layout is handled in createUI with absolute positions
    // In a production app, we'd implement proper auto-layout
}

void PresetBrowserView::setPresets(const std::vector<PresetEntry>& presets) {
    allPresets = presets;
    rebuildFilteredList();
    refreshList();
}

void PresetBrowserView::setAvailableGroups(const std::vector<uint8_t>& groups) {
    // Already populated in createFilterBar
}

void PresetBrowserView::setAvailablePeriods(const std::vector<uint8_t>& periods) {
    // Already populated in createFilterBar
}

void PresetBrowserView::setAvailableBlocks(const std::vector<char>& blocks) {
    // Already populated in createFilterBar
}

void PresetBrowserView::setAvailableCategories(const std::vector<std::pair<int, std::string>>& categories) {
    // Already populated in createFilterBar
}

void PresetBrowserView::setFilter(const BrowserFilter& newFilter) {
    filter = newFilter;
    updateFilterDropdowns();
    applyFilter();
}

std::optional<PresetEntry> PresetBrowserView::getSelectedEntry() const {
    if (selectedIndex >= 0 && selectedIndex < static_cast<int>(filteredPresets.size())) {
        return filteredPresets[selectedIndex];
    }
    return std::nullopt;
}

void PresetBrowserView::refreshList() {
    if (presetList) {
        presetList->invalidate();
        // Update result count
        if (resultCountLabel) {
            std::string countText = std::to_string(filteredPresets.size()) + " preset" + 
                (filteredPresets.size() == 1 ? "" : "s");
            if (filter.isActive()) {
                countText += " (filtered from " + std::to_string(allPresets.size()) + ")";
            }
            resultCountLabel->setText(VSTGUI::UTF8String(countText));
        }
    }
}

void PresetBrowserView::showSaveDialog(bool show) {
    if (saveDialog) {
        saveDialog->setVisible(show);
        if (show) {
            saveDialog->bringToFront();
            saveNameField->setText(VSTGUI::UTF8String(""));
            saveAuthorField->setText(VSTGUI::UTF8String(""));
            saveTagsField->setText(VSTGUI::UTF8String(""));
            // Focus name field
            if (getFrame()) {
                getFrame()->setFocusView(saveNameField);
            }
        }
    }
}

void PresetBrowserView::draw(VSTGUI::CDrawContext* context) {
    VSTGUI::CViewContainer::draw(context);
    
    // Draw background
    VSTGUI::CRect viewRect = getViewSize();
    context->setFillColor(backgroundColor);
    context->drawRect(viewRect, VSTGUI::kDrawFilled);
}

int32_t PresetBrowserView::onKeyDown(VstKeyCode& keyCode) {
    // Handle global keyboard shortcuts
    if (keyCode.virt == VKEY_ESCAPE) {
        if (saveDialog && saveDialog->isVisible()) {
            onSaveDialogCancel();
            return 1;
        }
        if (!filter.searchQuery.empty()) {
            filter.searchQuery.clear();
            if (searchField) {
                searchField->setText(VSTGUI::UTF8String(""));
            }
            applyFilter();
            return 1;
        }
    }
    
    if (keyCode.virt == VKEY_RETURN || keyCode.virt == VKEY_ENTER) {
        if (saveDialog && saveDialog->isVisible()) {
            onSaveDialogOK();
            return 1;
        }
        if (selectedIndex >= 0) {
            loadSelectedPreset();
            return 1;
        }
    }
    
    if (keyCode.virt == VKEY_DOWN) {
        if (selectedIndex < static_cast<int>(filteredPresets.size()) - 1) {
            selectIndex(selectedIndex + 1);
            return 1;
        }
    }
    
    if (keyCode.virt == VKEY_UP) {
        if (selectedIndex > 0) {
            selectIndex(selectedIndex - 1);
            return 1;
        }
    }
    
    if (keyCode.virt == VKEY_HOME) {
        if (!filteredPresets.empty()) {
            selectIndex(0);
            return 1;
        }
    }
    
    if (keyCode.virt == VKEY_END) {
        if (!filteredPresets.empty()) {
            selectIndex(static_cast<int>(filteredPresets.size()) - 1);
            return 1;
        }
    }
    
    // Ctrl/Cmd+S to save
    if ((keyCode.virt == VKEY_S) && (keyCode.modifier & (MODIFIER_CONTROL | MODIFIER_COMMAND))) {
        if (delegate) {
            delegate->onSavePresetRequested();
        }
        return 1;
    }
    
    // Delete key for user presets
    if (keyCode.virt == VKEY_DELETE && selectedIndex >= 0) {
        auto entry = getSelectedEntry();
        if (entry && !entry->isFactory && delegate) {
            delegate->onDeletePresetRequested(entry->elementSymbol + "_" + std::to_string(entry->atomicNumber));
        }
        return 1;
    }
    
    return 0;
}

int32_t PresetBrowserView::onKeyUp(VstKeyCode& keyCode) {
    return 0;
}

VSTGUI::CMouseEventResult PresetBrowserView::onMouseDown(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    // Close save dialog if clicking outside
    if (saveDialog && saveDialog->isVisible()) {
        VSTGUI::CRect dialogRect = saveDialog->getViewSize();
        if (!dialogRect.pointInside(where)) {
            // Check if click is on dialog
            VSTGUI::CPoint localWhere = where;
            localWhere.offset(-dialogRect.left, -dialogRect.top);
            if (!dialogRect.pointInside(where)) {
                onSaveDialogCancel();
                return VSTGUI::kMouseEventHandled;
            }
        }
    }
    return VSTGUI::kMouseEventHandled;
}

VSTGUI::CMouseEventResult PresetBrowserView::onMouseUp(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    return VSTGUI::kMouseEventHandled;
}

VSTGUI::CMouseEventResult PresetBrowserView::onMouseMoved(VSTGUI::CPoint& where, const VSTGUI::CButtonState& buttons) {
    return VSTGUI::kMouseEventHandled;
}

void PresetBrowserView::valueChanged(VSTGUI::CControl* pControl) {
    if (!pControl) return;
    
    int32_t tag = pControl->getTag();
    
    switch (tag) {
        case 1000: // Search field
            if (searchField) {
                pendingSearchQuery = searchField->getText().getString();
                // Debounce search
                if (!searchDebounceTimer) {
                    searchDebounceTimer = new VSTGUI::CVSTGUITimer(this, 150); // 150ms debounce
                    searchDebounceTimer->start();
                } else {
                    searchDebounceTimer->stop();
                    searchDebounceTimer->start();
                }
            }
            break;
            
        case 1001: // Clear search
            if (searchField) {
                searchField->setText(VSTGUI::UTF8String(""));
            }
            filter.searchQuery.clear();
            pendingSearchQuery.clear();
            applyFilter();
            if (delegate) {
                delegate->onSearchQueryChanged("");
            }
            break;
            
        case 2000: // Group filter
            if (groupFilterMenu) {
                int32_t selected = groupFilterMenu->getSelectedItemIndex();
                if (selected == 0) {
                    filter.group.reset();
                } else {
                    filter.group = static_cast<uint8_t>(selected);
                }
                applyFilter();
                if (delegate) {
                    delegate->onFilterChanged(filter);
                }
            }
            break;
            
        case 2001: // Period filter
            if (periodFilterMenu) {
                int32_t selected = periodFilterMenu->getSelectedItemIndex();
                if (selected == 0) {
                    filter.period.reset();
                } else {
                    filter.period = static_cast<uint8_t>(selected);
                }
                applyFilter();
                if (delegate) {
                    delegate->onFilterChanged(filter);
                }
            }
            break;
            
        case 2002: // Block filter
            if (blockFilterMenu) {
                int32_t selected = blockFilterMenu->getSelectedItemIndex();
                if (selected == 0) {
                    filter.block.reset();
                } else {
                    // Map index to block char: 1=s, 2=p, 3=d, 4=f
                    static const char blocks[] = {'s', 'p', 'd', 'f'};
                    if (selected > 0 && selected <= 4) {
                        filter.block = blocks[selected - 1];
                    }
                }
                applyFilter();
                if (delegate) {
                    delegate->onFilterChanged(filter);
                }
            }
            break;
            
        case 2003: // Category filter
            if (categoryFilterMenu) {
                int32_t selected = categoryFilterMenu->getSelectedItemIndex();
                if (selected == 0) {
                    filter.category.reset();
                } else {
                    filter.category = selected - 1; // 0-9
                }
                applyFilter();
                if (delegate) {
                    delegate->onFilterChanged(filter);
                }
            }
            break;
            
        case 2004: // Type filter
            if (typeFilterMenu) {
                int32_t selected = typeFilterMenu->getSelectedItemIndex();
                if (selected == 0) {
                    filter.isFactory.reset();
                } else if (selected == 1) {
                    filter.isFactory = true;
                } else if (selected == 2) {
                    filter.isFactory = false;
                }
                applyFilter();
                if (delegate) {
                    delegate->onFilterChanged(filter);
                }
            }
            break;
            
        case 3000: // Save dialog cancel
            onSaveDialogCancel();
            break;
            
        case 3001: // Save dialog OK
            onSaveDialogOK();
            break;
    }
}

int32_t PresetBrowserView::controlModifierClicked(VSTGUI::CControl* pControl, VSTGUI::CButtonState button) {
    return 0;
}

void PresetBrowserView::applyFilter() {
    filter.searchQuery = pendingSearchQuery;
    rebuildFilteredList();
    refreshList();
    
    if (delegate) {
        delegate->onFilterChanged(filter);
    }
}

void PresetBrowserView::rebuildFilteredList() {
    filteredPresets.clear();
    
    for (const auto& entry : allPresets) {
        bool match = true;
        
        if (filter.group.has_value() && entry.group != filter.group.value()) {
            match = false;
        }
        if (filter.period.has_value() && entry.period != filter.period.value()) {
            match = false;
        }
        if (filter.block.has_value() && entry.block != filter.block.value()) {
            match = false;
        }
        if (filter.category.has_value() && entry.atomicNumber >= 1 && entry.atomicNumber <= 94) {
            // Simplified - would need actual category mapping
            // For now we'll skip category filter
        }
        if (filter.isFactory.has_value() && entry.isFactory != filter.isFactory.value()) {
            match = false;
        }
        if (!filter.searchQuery.empty()) {
            std::string query = filter.searchQuery;
            std::transform(query.begin(), query.end(), query.begin(), ::tolower);
            
            std::string nameLower = entry.name;
            std::transform(nameLower.begin(), nameLower.end(), nameLower.begin(), ::tolower);
            std::string symbolLower = entry.elementSymbol;
            std::transform(symbolLower.begin(), symbolLower.end(), symbolLower.begin(), ::tolower);
            std::string elemNameLower = entry.elementName;
            std::transform(elemNameLower.begin(), elemNameLower.end(), elemNameLower.begin(), ::tolower);
            std::string authorLower = entry.author;
            std::transform(authorLower.begin(), authorLower.end(), authorLower.begin(), ::tolower);
            
            bool textMatch = nameLower.find(query) != std::string::npos ||
                           symbolLower.find(query) != std::string::npos ||
                           elemNameLower.find(query) != std::string::npos ||
                           authorLower.find(query) != std::string::npos;
            
            // Check tags
            for (const auto& tag : entry.tags) {
                std::string tagLower = tag;
                std::transform(tagLower.begin(), tagLower.end(), tagLower.begin(), ::tolower);
                if (tagLower.find(query) != std::string::npos) {
                    textMatch = true;
                    break;
                }
            }
            
            if (!textMatch) {
                match = false;
            }
        }
        
        if (match) {
            filteredPresets.push_back(entry);
        }
    }
    
    // Reset selection
    if (filteredPresets.empty()) {
        selectedIndex = -1;
    } else if (selectedIndex >= static_cast<int>(filteredPresets.size())) {
        selectedIndex = static_cast<int>(filteredPresets.size()) - 1;
    }
}

void PresetBrowserView::selectIndex(int index) {
    if (index >= 0 && index < static_cast<int>(filteredPresets.size())) {
        selectedIndex = index;
        
        // Ensure visible in list
        if (presetList) {
            presetList->setSelectedRow(index);
            presetList->makeRowVisible(index);
        }
        
        // Notify delegate
        if (delegate) {
            delegate->onPresetSelected(filteredPresets[index], index);
        }
        
        refreshList();
    }
}

void PresetBrowserView::loadSelectedPreset() {
    if (selectedIndex >= 0 && delegate) {
        delegate->onPresetLoadRequested(filteredPresets[selectedIndex], selectedIndex);
    }
}

void PresetBrowserView::onSaveDialogOK() {
    if (!validateSaveDialogInput()) {
        return;
    }
    
    std::string name = saveNameField->getText().getString();
    std::string author = saveAuthorField->getText().getString();
    std::string tagsStr = saveTagsField->getText().getString();
    
    // Parse tags
    std::vector<std::string> tags;
    if (!tagsStr.empty()) {
        size_t start = 0;
        while (start < tagsStr.size()) {
            size_t end = tagsStr.find(',', start);
            if (end == std::string::npos) end = tagsStr.size();
            std::string tag = tagsStr.substr(start, end - start);
            // Trim whitespace
            tag.erase(0, tag.find_first_not_of(" \t"));
            tag.erase(tag.find_last_not_of(" \t") + 1);
            if (!tag.empty()) {
                tags.push_back(tag);
            }
            start = end + 1;
        }
    }
    
    if (delegate) {
        // We need the current preset state - this would come from the editor
        // For now, delegate handles getting current state
        delegate->onSavePresetRequested();
    }
    
    showSaveDialog(false);
}

void PresetBrowserView::onSaveDialogCancel() {
    showSaveDialog(false);
}

bool PresetBrowserView::validateSaveDialogInput() {
    std::string name = saveNameField->getText().getString();
    if (name.empty()) {
        // Show error - name is required
        return false;
    }
    return true;
}

void PresetBrowserView::updateFilterDropdowns() {
    if (groupFilterMenu) {
        groupFilterMenu->setSelectedItemIndex(filter.group.value_or(0));
    }
    if (periodFilterMenu) {
        periodFilterMenu->setSelectedItemIndex(filter.period.value_or(0));
    }
    if (blockFilterMenu) {
        int index = 0;
        if (filter.block.has_value()) {
            static const char blocks[] = {'s', 'p', 'd', 'f'};
            for (int i = 0; i < 4; ++i) {
                if (blocks[i] == filter.block.value()) {
                    index = i + 1;
                    break;
                }
            }
        }
        blockFilterMenu->setSelectedItemIndex(index);
    }
    if (categoryFilterMenu) {
        categoryFilterMenu->setSelectedItemIndex(filter.category.value_or(-1) + 1);
    }
    if (typeFilterMenu) {
        int index = 0;
        if (filter.isFactory.has_value()) {
            index = filter.isFactory.value() ? 1 : 2;
        }
        typeFilterMenu->setSelectedItemIndex(index);
    }
}

} // namespace PeriodicInstruments