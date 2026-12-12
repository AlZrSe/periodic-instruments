# User Stories — MVP-11: Runtime Element Switching and Patch Loading

## Epic
As a sound designer using Periodic Instruments, I want to switch between the 94 elements at runtime and save/load element presets so that I can quickly audition different elemental timbres and build a personal library of sounds without restarting the plugin.

---

## User Stories

### US-11.1: Runtime Element Switching
**As a** music producer  
**I want to** switch between any of the 94 elements (H–Pu) at runtime via the plugin UI or DAW automation  
**So that** I can audition different elemental timbres instantly without reloading the plugin

**Details:**
- Element selector parameter (index 1) already exists with 94 discrete values
- Switching must be glitch-free on the audio thread (no allocations)
- Active voices should transition smoothly — sustain pedal held notes should continue with new element's engine
- When element category changes (e.g., AlkaliMetal → Lanthanide), voice engines must swap
- UI (periodic table) must reflect current element and sync bidirectionally with parameter

### US-11.2: Macro Knob Persistence Per Element
**As a** sound designer  
**I want** the four macro knobs (Mass, Reactivity, State, Radiance) to maintain their values when switching elements  
**So that** I can compare how the same macro settings sound across different elements

**Alternative behavior (configurable):**
- Option A: Macros persist globally (current values apply to new element)
- Option B: Macros reset to element defaults on switch
- Default: Option A (persistence) for sound design workflow

### US-11.3: Element Preset Save
**As a** sound designer  
**I want to** save the current element's full state (macro knobs + any element-specific parameters) as a preset  
**So that** I can recall my custom sounds later

**Saved state includes:**
- Atomic number (1–94)
- Hydrogen dual mode (alkali/halogen) if element = Hydrogen
- Four macro knob values (Mass, Reactivity, State, Radiance)
- Engine-specific patch parameters (SubtractivePatch, FMPatch, etc.)
- Preset name, author, version metadata

### US-11.4: Element Preset Load
**As a** sound designer  
**I want to** load a previously saved element preset  
**So that** I can instantly recall my custom sounds

**Loading behavior:**
- Restores element selector to preset's atomic number
- Restores macro knob values
- Restores engine-specific patch parameters
- Triggers engine swap if category differs from current
- Updates UI to reflect loaded element

### US-11.5: VST3 Preset Compatibility
**As a** DAW user  
**I want** element presets to work with my DAW's native preset system (VST3 preset format)  
**So that** I can use host preset browsing, automation, and project recall

**Requirements:**
- Implement VST3 `IEditController::setComponentState` / `getComponentState`
- Serialize full plugin state (element + macros + engine patch) to `IBStream`
- Deserialize on plugin load / preset recall
- Support factory presets shipped with plugin

### US-11.6: Factory Presets Per Element
**As a** new user  
**I want** each element to have at least one factory preset demonstrating its character  
**So that** I can immediately hear what each element sounds like

**Details:**
- 94 factory presets (one per element) minimum
- Presets showcase the element's signature sound from `docs/elements.md`
- Stored as compiled-in resources or external `.vstpreset` files

---

## Acceptance Criteria Reference
See `acceptance-criteria.md` for detailed checklist.

## Test Scenarios Reference
See `test-scenarios.md` for verification procedures.