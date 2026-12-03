# User Stories — Task 009: Synthesis Engine Selection per Element Category

## Context
This task implements the core synthesis engine architecture for Periodic Instruments. Each element (H–Pu) belongs to a periodic table group/category (AlkaliMetal, AlkalineEarthMetal, TransitionMetal, etc.), and each category maps to a synthesis engine type. The MVP fully implements **Subtractive** (for most metals, halogens, noble gases) and **FM** (for lanthanides/rare earths); other engines (Wavetable, Granular, Physical Modeling) are provided as **validated stubs** that return silence but are selectable and tested.

This enables the "periodic table as instrument" concept: selecting an element from the UI chooses its synthesis engine, producing a timbral family resemblance within each group while keeping every element unique.

---

## User Stories

### US-001: Engine Kind Enumeration and Voice Engine Trait
**As a** DSP developer  
**I want** a unified `EngineKind` enum (5 variants) and a `VoiceEngine` trait  
**So that** all synthesis engines share a common interface for voice rendering, note handling, and patch loading

**Details:**
- `EngineKind`: `Subtractive`, `FM`, `Wavetable`, `Granular`, `PhysicalModeling`
- `VoiceEngine` trait with methods:
  - `render_block(&mut self, output: &mut [f32], params: &VoiceParams, block_size: usize)`
  - `note_on(&mut self, note: u8, velocity: u8, params: &VoiceParams)`
  - `note_off(&mut self, velocity: u8)`
  - `set_patch(&mut self, patch: &Patch)` (minimal for MVP)
  - `engine_kind(&self) -> EngineKind`
- Trait is `Send + Sync` for thread safety
- No allocations in trait methods (especially `render_block`)

---

### US-002: Factory Maps Element Category to Engine Kind
**As a** sound designer  
**I want** each element category to automatically select its appropriate synthesis engine  
**So that** the periodic table UI naturally produces distinct timbral families per group

**Details:**
- Factory function: `EngineFactory::engine_for_category(category: ElementCategory) -> EngineKind`
- Mapping (per `docs/elements.md` group families):
  | ElementCategory | EngineKind | Rationale |
  |-----------------|------------|-----------|
  | AlkaliMetal | Subtractive | Bright plucks, fast transients |
  | AlkalineEarthMetal | Subtractive | Percussive mallet pings |
  | TransitionMetal | Subtractive | Hard metallic clangs |
  | PostTransitionMetal | Subtractive | Softer metallic tones |
  | Metalloid | FM | Glassy/bell-like (Boron), smooth pads |
  | Nonmetal | Subtractive | Carbon (Wavetable stub), others subtractive |
  | Halogen | Subtractive | Sharp, biting stabs |
  | NobleGas | Subtractive | Airy, glowing drones |
  | Lanthanide | FM | Rare-earth shimmer, formant sweep |
  | Actinide | Granular (stub) | Radioactive, unstable, long decay |
- Factory returns `EngineKind`; engine instantiation separate
- Hydrogen (dual mode) defaults to Subtractive (alkali-like); halogen mode via patch

---

### US-003: Subtractive Engine Produces Sound
**As a** plugin user  
**I want** the Subtractive engine to generate audible output for most elements  
**So that** I can play and hear the instrument immediately

**Details:**
- Implements classic subtractive synthesis: Oscillator → Filter → Amp Envelope
- Oscillator: uses existing `Oscillator` with `Waveform` (Sine, Saw, Square, Triangle, Noise) from `ElementConfig`
- Filter: uses existing `Filter` (SVF, 2-pole/4-pole) with cutoff/resonance from `VoiceParams.effective_cutoff/resonance()`
- Envelope: uses existing `Envelope` (ADSR) with times from `VoiceParams.effective_attack/decay/sustain/release()`
- Macros mapped per `docs/elements.md`:
  - Mass → decay length, low-end weight, sub amount
  - Reactivity → filter brightness/cutoff, attack speed
  - State → envelope sustain, curve
  - Radiance → spectral shift, formant
- Per-element base config from `ElementConfig::from_atomic_number()`
- Zero allocations on audio thread; all state in engine struct
- Polyphony: up to 64 voices (each voice owns engine instance)

---

### US-004: FM Engine Produces Sound for Lanthanides
**As a** plugin user  
**I want** the FM engine to generate the characteristic "rare-earth shimmer" for lanthanides  
**So that** elements Ce–Lu have their distinct timbral family

**Details:**
- 2-operator FM (Carrier + Modulator) — sufficient for MVP
- Carrier frequency = note pitch; Modulator frequency = Carrier × Ratio
- Ratio controlled by **Radiance** macro (0.0 = 0.5×, 0.5 = 1.0×, 1.0 = 2.0×)
- Modulation index controlled by **Reactivity** macro (0.0 = 0.0, 1.0 = 10.0)
- Separate ADSR envelopes for Carrier and Modulator amplitudes
- Modulator envelope can be faster for "chiff" on attack
- Waveforms: both operators use Sine (classic FM)
- Macros mapped for lanthanide character:
  - Reactivity → modulation index (brightness, "shimmer")
  - Radiance → frequency ratio (spectral color: green=upper-mid, red=low-mid, etc.)
  - Mass → decay/release length (heavier = longer)
  - State → envelope sustain/curve
- Zero allocations on audio thread

---

### US-005: Stub Engines Are Selectable and Tested
**As a** developer  
**I want** Wavetable, Granular, and Physical Modeling engines as validated stubs  
**So that** the factory/selection pipeline is fully tested and future engines can be added without architectural changes

**Details:**
- Each stub implements `VoiceEngine` trait
- `render_block`: fills output with silence (0.0), optionally logs "stub" in debug builds
- `note_on`/`note_off`/`set_patch`: no-op, return `Ok(())`
- Selectable via `EngineFactory::create_engine(EngineKind::Wavetable, sample_rate)` etc.
- Unit tests verify:
  - Factory returns correct `EngineKind` for each category
  - All 5 engine kinds can be instantiated
  - Stub engines don't panic, return silence
  - Engine kind reported correctly via `engine_kind()`
- No audio output expected; these are architectural placeholders

---

### US-006: Voice Holds Engine Instance; Element Change Swaps Engine
**As a** DSP developer  
**I want** each voice to own its engine instance, with engine swap on element/category change  
**So that** polyphonic playback works correctly and element switching is glitch-free

**Details:**
- `Voice` struct contains `engine: Box<dyn VoiceEngine>`
- On `note_on`: if voice is new or element changed, create/select engine via factory
- Engine swap only when `ElementCategory` changes (not on every note)
- Old engine dropped (Rust cleanup), new engine created — acceptable for note boundaries
- For sustain pedal: engine persists across note_off/note_on retriggers
- Render path in processor: `voice.engine.render_block(output, &voice_params, block_size)`

---

### US-007: Patch Integration (Task 008 Dependency)
**As a** sound designer  
**I want** patches to store and recall engine-specific parameters  
**So that** presets work across all engine types

**Details:**
- Minimal `Patch` struct for MVP:
  ```rust
  struct Patch {
      engine_kind: EngineKind,
      // Engine-specific params (opaque bytes or typed per engine)
      subtractive_params: Option<SubtractivePatch>,
      fm_params: Option<FMPatch>,
      // Stubs: None
  }
  ```
- `set_patch` on engine applies stored params
- Factory uses patch `engine_kind` if present, else derives from element category
- Full patch system in Task 008; this task provides the engine interface

---

## Non-Functional Requirements

| Requirement | Detail |
|-------------|--------|
| **Real-time safety** | Zero allocations in `render_block`, `note_on`, `note_off`; all state pre-allocated |
| **Thread safety** | Engines owned by voice (audio thread); factory called from UI thread only for creation |
| **Performance** | Subtractive: 1 osc + 1 filter + 1 env/voice; FM: 2 ops + 2 envs/voice; target < 1% CPU at 48k/512 |
| **Engine swap latency** | Engine swap on element change only; acceptable at note boundaries (< 1ms) |
| **Build** | `cargo build --release` passes; clippy clean; fmt clean |
| **Extensibility** | New engine kinds added by: new variant + impl VoiceEngine + factory entry |

---

## Dependencies
- **Task 005 (DONE ✅)**: Core DSP — Oscillator, Filter, Envelope, VoiceParams, ElementConfig, VoiceManager
- **Task 008 (in progress/parallel)**: Patches/Presets — provides `Patch` struct for `set_patch`
- **Blocks**: Task 010 (Element Definitions — per-element configs), Task 011 (FX Chains), Task 012 (UI — Periodic Table View)

---

## Out of Scope for This Task
- Per-element parameter mappings (Task 010)
- Effects chains (Task 011)
- UI/Periodic Table View (Task 012)
- Full preset browser (Task 008)
- MPE parameter extensions (Task 008)
- Resource loading (samples, wavetables, IRs) — Task 013+

---

## Definition of Ready (for SWE)
- [ ] This spec is reviewed and approved
- [ ] Task 005 code review complete (all ACs verified)
- [ ] `ElementCategory` enum confirmed in `src/elements/mod.rs`
- [ ] `VoiceParams` and `ElementConfig` APIs stable (from Task 005)
- [ ] Target sample rates/block sizes confirmed (44.1k–192k, 64–4096)