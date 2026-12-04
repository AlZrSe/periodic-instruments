# Task 010: Periodic Table View — Element Selection UI

## Status: TODO

## Description
Implement the main periodic table view UI that allows users to visually select elements (H–Pu) by clicking/tapping on the periodic table. This is the primary navigation and element selection interface for the plugin.

## Dependencies
- Task 008 (Property-to-DSP Mapping) must be `done` and closed — provides `ElementRegistry` with all 94 elements and their properties
- Task 009 (Synthesis Engine Selection) must be `done` and closed — provides engine category mapping for visual grouping
- Task 003 (Parameter System) must be `done` — provides element selector parameter automation

## Acceptance Criteria
- [ ] Periodic table renders all 94 elements (H–Pu) in correct IUPAC layout (18 groups × 7 periods + f-block)
- [ ] Element cells show symbol, atomic number, and category color coding
- [ ] Click/tap on element selects it and updates the element selector parameter
- [ ] Selected element highlighted with clear visual feedback
- [ ] Current element displayed in header with name, symbol, atomic number
- [ ] Category legend shows color mapping for 10 ElementCategories
- [ ] Hydrogen dual-mode toggle accessible from H cell (alkali/halogen mode)
- [ ] f-block (lanthanides/actinides) rendered below main table, scrollable if needed
- [ ] Responsive layout: works at MIN_WIDTH×MIN_HEIGHT (800×600) and scales to DEFAULT_WIDTH×DEFAULT_HEIGHT (1200×800)
- [ ] Keyboard navigation: arrow keys move selection, Enter confirms
- [ ] Parameter automation: DAW automation of element selector updates UI selection
- [ ] Tooltip on hover shows full element name, category, synthesis engine type
- [ ] Color-blind safe palette for category colors
- [ ] 60 FPS rendering at default size

## Test Scenarios

### TS-001: Table Layout & Rendering
- All 94 elements present in correct positions
- Group 1–18 columns align correctly
- Periods 1–7 rows align correctly
- Lanthanides (Ce–Lu) in f-block row 1
- Actinides (Ac–Pu) in f-block row 2
- Hydrogen at top-left (Group 1, Period 1)
- Plutonium at bottom-right of actinides

### TS-002: Element Selection
- Click element → parameter updates → voice engine changes
- Click same element twice → no parameter change (idempotent)
- Rapid clicks → no crashes, last click wins
- Hydrogen dual-mode toggle switches mode and updates parameter

### TS-003: Visual Feedback
- Selected element has distinct border/glow
- Hover shows tooltip with element info
- Category colors match legend
- Current element header updates immediately

### TS-004: Parameter Automation Sync
- DAW writes element parameter → UI updates selection
- UI selection → DAW reads parameter → correct value
- Automation lane shows element changes correctly

### TS-005: Keyboard Navigation
- Arrow keys move selection in 2D grid (wrap at edges)
- Period jump: Ctrl+Up/Down moves by period
- Group jump: Shift+Left/Right moves by group
- Enter/Space confirms selection (same as click)
- Escape clears tooltip/focus

### TS-006: Responsive Layout
- Renders correctly at 800×600 (minimum)
- Renders correctly at 1200×800 (default)
- Scales smoothly between sizes
- f-block scrollable if width constrained
- No overlap/clipping at any supported size

### TS-007: Performance
- Initial render < 100ms
- Selection change < 16ms (1 frame at 60 FPS)
- Hover tooltip < 5ms
- Memory stable during extended use

## Implementation Notes

### Module Structure
```
src/ui/
├── periodic_table/
│   ├── mod.rs           # Public API: PeriodicTableView, ElementCell
│   ├── layout.rs        # IUPAC table layout calculations
│   ├── cell.rs          # ElementCell widget (symbol, number, color)
│   ├── legend.rs        # Category legend widget
│   ├── header.rs        # Current element header widget
│   ├── tooltips.rs      # Tooltip system
│   └── keyboard.rs      # Keyboard navigation handler
```

### Data Flow
1. `ElementRegistry` (from Task 008) provides static element data
2. `EngineFactory` (from Task 009) provides category→engine mapping
3. UI reads current element from `EditorState.current_element: u8`
4. On selection: send `EditorMessage::ElementSelected(atomic_number)`
5. Processor updates element selector parameter → audio thread picks up

### Iced Widgets
- Use `iced::widget::{Button, Container, Column, Row, Scrollable, Tooltip}`
- Custom `ElementCell` widget for consistent styling
- `Color` palette from category mapping in `src/elements/category.rs`

### Category Colors (from docs/elements.md groups)
| Category | Example Elements | Suggested Hue |
|----------|------------------|---------------|
| AlkaliMetal | H, Li, Na, K... | Yellow/Gold |
| AlkalineEarthMetal | Be, Mg, Ca... | Orange |
| TransitionMetal | Sc, Ti, V, Cr... | Blue |
| PostTransitionMetal | Al, Ga, In, Tl... | Teal |
| Metalloid | B, Si, Ge, As... | Purple |
| Nonmetal | C, N, O, P, S... | Green |
| Halogen | F, Cl, Br, I... | Red |
| NobleGas | He, Ne, Ar, Kr... | Cyan |
| Lanthanide | La–Lu | Pink/Magenta |
| Actinide | Ac–Pu | Dark Red/Brown |

### Hydrogen Dual Mode
- H cell shows both alkali (H⁺) and halogen (H⁻) indicators
- Toggle button in cell or long-press/right-click
- Updates `ElementSpec.dual_mode` flag and parameter

## Branch Strategy
- **Feature branch:** `task/010-periodic-table-view` (created from `main`)
- **SWE commits to feature branch only**
- **Merge to `main` only via PR** after CI + QA + PM acceptance

## Related Issues/Tasks
- **Depends on:** Task 008, Task 009, Task 003
- **Blocks:** Task 011 (Preset Browser — needs element context), Task 012 (Macro Knobs — needs element selection)
- **Integration testing:** Task 020 (Pluginval — editor open/close tests)

## Definition of Done (Task 010)
- [ ] Periodic table renders all 94 elements in correct IUPAC layout
- [ ] Element selection updates parameter and triggers engine swap
- [ ] Visual feedback: selection highlight, hover tooltip, category legend
- [ ] Hydrogen dual-mode toggle functional
- [ ] Keyboard navigation fully implemented
- [ ] Parameter automation sync works both directions
- [ ] Responsive at min/max sizes
- [ ] 60 FPS rendering, <16ms selection latency
- [ ] Color-blind safe palette
- [ ] All unit tests pass (`cargo test --all`)
- [ ] Headless editor tests pass (open, select, close)
- [ ] Build passes Windows MSVC + Linux GNU
- [ ] Clippy clean, fmt clean
- [ ] PM acceptance review complete

**Then:** Orchestrator merges `task/010-periodic-table-view` → `main` via PR, closes GitHub Issue #10.