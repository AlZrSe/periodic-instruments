//! Element data — 94 const ElementSpec definitions (H through Pu)
//!
//! All data sourced from `docs/elements.md` roster.
//! Each element is a `const` for compile-time registry construction.

use crate::elements::spec::{ElementCategory, ElementSpec, EmissionColor, PhysicalState};

// ============================================================================
// Period 1: H–He
// ============================================================================

/// Hydrogen (Z=1) — dual mode: alkali-like / halogen-like
pub const HYDROGEN: ElementSpec = ElementSpec {
    atomic_number: 1,
    symbol: "H",
    name: "Hydrogen",
    category: ElementCategory::SBlock,
    group: 1,
    period: 1,
    block: 's',
    state_at_stp: PhysicalState::Gas,
    // CIAAW 2023 standard atomic weight [1.00784, 1.00811]
    atomic_mass: 1.008,
    // Pauling electronegativity
    electronegativity: 2.20,
    // NIST ASD first ionization energy 13.5984 eV
    ionization_energy: 13.598,
    // CRC Handbook: 0.08988 g/L at STP (g/L for gases per CRC convention)
    density: 0.0899,
    // CRC Handbook: 13.99 K
    melting_point: 13.99,
    // CRC Handbook: 20.271 K
    boiling_point: 20.27,
    // Common valence
    valence: 1,
    // Diamagnetic, no permanent magnetic moment
    magnetic_moment: 0.0,
    // NIST ASD: strongest emission lines in violet (Balmer series)
    emission_color: EmissionColor::Violet,
    // Stable isotopes exist (protium, deuterium)
    is_radioactive: false,
    half_life: f64::NAN,
    // Only Hydrogen has dual alkali/halogen mode
    dual_mode: true,
    sound_description: "Airy high sine pad with sparse harmonics (alkali-like openness) and a bright, reactive halogen-like edge",
    signature_fx: "Shimmer reverb, high-pass",
    human_feel: "Ethereal top-end layers, ambient beds, sharp transient accents (dual mode)",
    orchestral_color: "Piccolo harmonics, flutter-tongue, high register",
};

/// Helium (Z=2)
pub const HELIUM: ElementSpec = ElementSpec {
    atomic_number: 2,
    symbol: "He",
    name: "Helium",
    category: ElementCategory::SBlock,
    group: 18,
    period: 1,
    block: 's',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 4.003,
    electronegativity: 0.0,
    ionization_energy: 24.587,
    density: 0.1785,
    melting_point: 0.95,
    boiling_point: 4.22,
    valence: 0,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Red,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Breath-like noise pad, chorus, gentle delay",
    signature_fx: "Chorus, gentle delay",
    human_feel: "Light floating textures, intros",
    orchestral_color: "Flute, breath, high",
};

// ============================================================================
// Period 2: Li–Ne
// ============================================================================

/// Lithium (Z=3)
pub const LITHIUM: ElementSpec = ElementSpec {
    atomic_number: 3,
    symbol: "Li",
    name: "Lithium",
    category: ElementCategory::SBlock,
    group: 1,
    period: 2,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 6.94,
    electronegativity: 0.98,
    ionization_energy: 5.392,
    density: 0.534,
    melting_point: 453.65,
    boiling_point: 1603.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Crimson,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Bright pluck, quick decay, upper-mid emphasis",
    signature_fx: "Short plate reverb",
    human_feel: "Indie/electronic hooks, staccato lines",
    orchestral_color: "Pizzicato violin, sul ponticello, high",
};

/// Beryllium (Z=4)
pub const BERYLLIUM: ElementSpec = ElementSpec {
    atomic_number: 4,
    symbol: "Be",
    name: "Beryllium",
    category: ElementCategory::SBlock,
    group: 2,
    period: 2,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 9.012,
    electronegativity: 1.57,
    ionization_energy: 9.323,
    density: 1.85,
    melting_point: 1560.0,
    boiling_point: 2742.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::White,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Crisp mallet, very short decay, bright transient",
    signature_fx: "Tight room reverb",
    human_feel: "Percussive accents, bright transients",
    orchestral_color: "Glockenspiel, hard mallet, high",
};

/// Boron (Z=5)
pub const BORON: ElementSpec = ElementSpec {
    atomic_number: 5,
    symbol: "B",
    name: "Boron",
    category: ElementCategory::PBlock,
    group: 13,
    period: 2,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 10.81,
    electronegativity: 2.04,
    ionization_energy: 8.298,
    density: 2.34,
    melting_point: 2349.0,
    boiling_point: 4200.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Green,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Glassy FM bell, delay, light bitcrush",
    signature_fx: "Delay, light bitcrush",
    human_feel: "Melodic leads, chime arpeggios",
    orchestral_color: "Celesta, bright, high",
};

/// Carbon (Z=6)
pub const CARBON: ElementSpec = ElementSpec {
    atomic_number: 6,
    symbol: "C",
    name: "Carbon",
    category: ElementCategory::PBlock,
    group: 14,
    period: 2,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 12.011,
    electronegativity: 2.55,
    ionization_energy: 11.260,
    density: 2.267,
    melting_point: 3915.0,
    boiling_point: 4098.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Warm acoustic-ish tone, chorus, tape saturation",
    signature_fx: "Chorus, tape saturation",
    human_feel: "Rhythm parts, strummed pads",
    orchestral_color: "Acoustic guitar, strummed, mid",
};

/// Nitrogen (Z=7)
pub const NITROGEN: ElementSpec = ElementSpec {
    atomic_number: 7,
    symbol: "N",
    name: "Nitrogen",
    category: ElementCategory::PBlock,
    group: 15,
    period: 2,
    block: 'p',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 14.007,
    electronegativity: 3.04,
    ionization_energy: 14.534,
    density: 1.251,
    melting_point: 63.15,
    boiling_point: 77.36,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Cold pad, slow attack, long hall",
    signature_fx: "Long hall reverb",
    human_feel: "Cinematic drones, dark atmospheres",
    orchestral_color: "Low strings, sordino, low",
};

/// Oxygen (Z=8)
pub const OXYGEN: ElementSpec = ElementSpec {
    atomic_number: 8,
    symbol: "O",
    name: "Oxygen",
    category: ElementCategory::PBlock,
    group: 16,
    period: 2,
    block: 'p',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 15.999,
    electronegativity: 3.44,
    ionization_energy: 13.618,
    density: 1.429,
    melting_point: 54.36,
    boiling_point: 90.19,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Breath & air textures, phaser, widener",
    signature_fx: "Phaser, stereo widener",
    human_feel: "Vocal-like pads, spacious mixes",
    orchestral_color: "Flute, airy, high",
};

/// Fluorine (Z=9)
pub const FLUORINE: ElementSpec = ElementSpec {
    atomic_number: 9,
    symbol: "F",
    name: "Fluorine",
    category: ElementCategory::PBlock,
    group: 17,
    period: 2,
    block: 'p',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 18.998,
    electronegativity: 3.98,
    ionization_energy: 17.423,
    density: 1.696,
    melting_point: 53.48,
    boiling_point: 85.03,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Sharp biting lead, distortion, high-pass",
    signature_fx: "Distortion, high-pass",
    human_feel: "Aggressive synth leads, EDM hooks",
    orchestral_color: "Muted trumpet, staccato, high",
};

/// Neon (Z=10)
pub const NEON: ElementSpec = ElementSpec {
    atomic_number: 10,
    symbol: "Ne",
    name: "Neon",
    category: ElementCategory::PBlock,
    group: 18,
    period: 2,
    block: 'p',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 20.180,
    electronegativity: 0.0,
    ionization_energy: 21.565,
    density: 0.900,
    melting_point: 24.56,
    boiling_point: 27.07,
    valence: 0,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Orange,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Glowing sine lead, delay, chorus",
    signature_fx: "Delay, chorus",
    human_feel: "Retro/synthwave melodies",
    orchestral_color: "Glass harp, glowing, high",
};

// ============================================================================
// Period 3: Na–Ar
// ============================================================================

/// Sodium (Z=11)
pub const SODIUM: ElementSpec = ElementSpec {
    atomic_number: 11,
    symbol: "Na",
    name: "Sodium",
    category: ElementCategory::SBlock,
    group: 1,
    period: 3,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 22.990,
    electronegativity: 0.93,
    ionization_energy: 5.139,
    density: 0.971,
    melting_point: 370.87,
    boiling_point: 1156.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Yellow,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Salty bright pluck: light HF saturation + narrow upper-mid peak",
    signature_fx: "Spring reverb",
    human_feel: "Funky bass lines, plucky chords",
    orchestral_color: "Muted trumpet, staccato, mid-high",
};

/// Magnesium (Z=12)
pub const MAGNESIUM: ElementSpec = ElementSpec {
    atomic_number: 12,
    symbol: "Mg",
    name: "Magnesium",
    category: ElementCategory::SBlock,
    group: 2,
    period: 3,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 24.305,
    electronegativity: 1.31,
    ionization_energy: 7.646,
    density: 1.738,
    melting_point: 923.0,
    boiling_point: 1363.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::White,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Light metallic ping, short delay tail",
    signature_fx: "Short delay",
    human_feel: "Hi-hat-like accents, bright hits",
    orchestral_color: "Triangle, bright, high",
};

/// Aluminium (Z=13)
pub const ALUMINIUM: ElementSpec = ElementSpec {
    atomic_number: 13,
    symbol: "Al",
    name: "Aluminium",
    category: ElementCategory::PBlock,
    group: 13,
    period: 3,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 26.982,
    electronegativity: 1.61,
    ionization_energy: 5.986,
    density: 2.70,
    melting_point: 933.47,
    boiling_point: 2743.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::White,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Smooth metallic pad, flanger",
    signature_fx: "Flanger",
    human_feel: "Clean modern pads, pop ballads",
    orchestral_color: "Smooth strings, legato, mid",
};

/// Silicon (Z=14)
pub const SILICON: ElementSpec = ElementSpec {
    atomic_number: 14,
    symbol: "Si",
    name: "Silicon",
    category: ElementCategory::PBlock,
    group: 14,
    period: 3,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 28.085,
    electronegativity: 1.90,
    ionization_energy: 8.152,
    density: 2.33,
    melting_point: 1687.0,
    boiling_point: 3173.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Digital crystal tone, bitcrush, delay",
    signature_fx: "Bitcrush, delay",
    human_feel: "Chiptune, glitch, digital textures",
    orchestral_color: "Celesta, digital, high",
};

/// Phosphorus (Z=15)
pub const PHOSPHORUS: ElementSpec = ElementSpec {
    atomic_number: 15,
    symbol: "P",
    name: "Phosphorus",
    category: ElementCategory::PBlock,
    group: 15,
    period: 3,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 30.974,
    electronegativity: 2.19,
    ionization_energy: 10.487,
    density: 1.82,
    melting_point: 317.3,
    boiling_point: 553.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Green,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Glowing organic pad, tremolo, reverb",
    signature_fx: "Tremolo, reverb",
    human_feel: "Warm evolving pads, ambient",
    orchestral_color: "Tremolo strings, warm, mid",
};

/// Sulfur (Z=16)
pub const SULFUR: ElementSpec = ElementSpec {
    atomic_number: 16,
    symbol: "S",
    name: "Sulfur",
    category: ElementCategory::PBlock,
    group: 16,
    period: 3,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 32.06,
    electronegativity: 2.58,
    ionization_energy: 10.360,
    density: 2.07,
    melting_point: 388.36,
    boiling_point: 717.87,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Yellow,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Gritty acidic lead, distortion, filter sweep",
    signature_fx: "Distortion, filter sweep",
    human_feel: "Industrial, aggressive sequences",
    orchestral_color: "Brass, sforzando, mid",
};

/// Chlorine (Z=17)
pub const CHLORINE: ElementSpec = ElementSpec {
    atomic_number: 17,
    symbol: "Cl",
    name: "Chlorine",
    category: ElementCategory::PBlock,
    group: 17,
    period: 3,
    block: 'p',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 35.45,
    electronegativity: 3.16,
    ionization_energy: 12.968,
    density: 3.214,
    melting_point: 171.6,
    boiling_point: 239.11,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Sharp pungent stab, ring mod, delay",
    signature_fx: "Ring mod, delay",
    human_feel: "Stabs, risers, transition FX",
    orchestral_color: "Brass, sforzando, mid",
};

/// Argon (Z=18)
pub const ARGON: ElementSpec = ElementSpec {
    atomic_number: 18,
    symbol: "Ar",
    name: "Argon",
    category: ElementCategory::PBlock,
    group: 18,
    period: 3,
    block: 'p',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 39.948,
    electronegativity: 0.0,
    ionization_energy: 15.760,
    density: 1.784,
    melting_point: 83.81,
    boiling_point: 87.30,
    valence: 0,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Blue,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Deep inert drone, low-pass, sub bass",
    signature_fx: "Low-pass, sub bass",
    human_feel: "Bass drones, sub foundations",
    orchestral_color: "Contrabass, sul tasto, low",
};

// ============================================================================
// Period 4: K–Kr
// ============================================================================

/// Potassium (Z=19)
pub const POTASSIUM: ElementSpec = ElementSpec {
    atomic_number: 19,
    symbol: "K",
    name: "Potassium",
    category: ElementCategory::SBlock,
    group: 1,
    period: 4,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 39.098,
    electronegativity: 0.82,
    ionization_energy: 4.341,
    density: 0.862,
    melting_point: 336.53,
    boiling_point: 1032.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Violet,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Soft warm keys, rounded transients, gentle saturation",
    signature_fx: "Tape saturation",
    human_feel: "Piano-like chords, singer-songwriter beds",
    orchestral_color: "Warm piano, una corda, mid",
};

/// Calcium (Z=20)
pub const CALCIUM: ElementSpec = ElementSpec {
    atomic_number: 20,
    symbol: "Ca",
    name: "Calcium",
    category: ElementCategory::SBlock,
    group: 2,
    period: 4,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 40.078,
    electronegativity: 1.00,
    ionization_energy: 6.113,
    density: 1.55,
    melting_point: 1115.0,
    boiling_point: 1757.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Orange,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Bone-dry percussive hit, no sustain",
    signature_fx: "Room reverb",
    human_feel: "Dry drums, tight grooves",
    orchestral_color: "Snare rimshot, dry, mid",
};

/// Scandium (Z=21)
pub const SCANDIUM: ElementSpec = ElementSpec {
    atomic_number: 21,
    symbol: "Sc",
    name: "Scandium",
    category: ElementCategory::DBlock,
    group: 3,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 44.956,
    electronegativity: 1.36,
    ionization_energy: 6.562,
    density: 2.985,
    melting_point: 1814.0,
    boiling_point: 3109.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Light metallic ping, airy high",
    signature_fx: "Short delay",
    human_feel: "Bright accents, light percussion",
    orchestral_color: "High triangle, bright",
};

/// Titanium (Z=22)
pub const TITANIUM: ElementSpec = ElementSpec {
    atomic_number: 22,
    symbol: "Ti",
    name: "Titanium",
    category: ElementCategory::DBlock,
    group: 4,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 47.867,
    electronegativity: 1.54,
    ionization_energy: 6.828,
    density: 4.506,
    melting_point: 1941.0,
    boiling_point: 3560.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Strong clean metallic clang, tight",
    signature_fx: "Convolution reverb",
    human_feel: "Punchy hits, modern percussion",
    orchestral_color: "Timpani, hard mallet, mid-high",
};

/// Vanadium (Z=23)
pub const VANADIUM: ElementSpec = ElementSpec {
    atomic_number: 23,
    symbol: "V",
    name: "Vanadium",
    category: ElementCategory::DBlock,
    group: 5,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 50.942,
    electronegativity: 1.63,
    ionization_energy: 6.746,
    density: 6.11,
    melting_point: 2183.0,
    boiling_point: 3680.0,
    valence: 5,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Hard metallic tone, gritty edge",
    signature_fx: "Distortion, delay",
    human_feel: "Industrial stabs, edgy leads",
    orchestral_color: "Stopped horn, fortissimo, mid",
};

/// Chromium (Z=24)
pub const CHROMIUM: ElementSpec = ElementSpec {
    atomic_number: 24,
    symbol: "Cr",
    name: "Chromium",
    category: ElementCategory::DBlock,
    group: 6,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 51.996,
    electronegativity: 1.66,
    ionization_energy: 6.767,
    density: 7.19,
    melting_point: 2180.0,
    boiling_point: 2944.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Bright hard metal clang, shimmer",
    signature_fx: "Shimmer reverb",
    human_feel: "Sharp metallic hits, bright leads",
    orchestral_color: "Bright trumpet, staccato, high",
};

/// Manganese (Z=25)
pub const MANGANESE: ElementSpec = ElementSpec {
    atomic_number: 25,
    symbol: "Mn",
    name: "Manganese",
    category: ElementCategory::DBlock,
    group: 7,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 54.938,
    electronegativity: 1.55,
    ionization_energy: 7.434,
    density: 7.43,
    melting_point: 1519.0,
    boiling_point: 2334.0,
    valence: 2,
    magnetic_moment: 5.92,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Dry brittle metal ping, tight room",
    signature_fx: "Tight room",
    human_feel: "Dry percussion, tight grooves",
    orchestral_color: "Rimshot, dry, mid",
};

/// Iron (Z=26)
pub const IRON: ElementSpec = ElementSpec {
    atomic_number: 26,
    symbol: "Fe",
    name: "Iron",
    category: ElementCategory::DBlock,
    group: 8,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 55.845,
    electronegativity: 1.83,
    ionization_energy: 7.902,
    density: 7.874,
    melting_point: 1811.0,
    boiling_point: 3134.0,
    valence: 2,
    magnetic_moment: 2.22,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Heavy metallic clang, distortion",
    signature_fx: "Distortion, convolution reverb",
    human_feel: "Rock/metal riffs, impact hits",
    orchestral_color: "Anvil, struck, low-mid",
};

/// Cobalt (Z=27)
pub const COBALT: ElementSpec = ElementSpec {
    atomic_number: 27,
    symbol: "Co",
    name: "Cobalt",
    category: ElementCategory::DBlock,
    group: 9,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 58.933,
    electronegativity: 1.88,
    ionization_energy: 7.881,
    density: 8.90,
    melting_point: 1768.0,
    boiling_point: 3200.0,
    valence: 2,
    magnetic_moment: 1.72,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Warm magnetic metal tone, chorus",
    signature_fx: "Chorus, analog delay",
    human_feel: "Warm leads, soulful textures",
    orchestral_color: "French horn, legato, mid",
};

/// Nickel (Z=28)
pub const NICKEL: ElementSpec = ElementSpec {
    atomic_number: 28,
    symbol: "Ni",
    name: "Nickel",
    category: ElementCategory::DBlock,
    group: 10,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 58.693,
    electronegativity: 1.91,
    ionization_energy: 7.640,
    density: 8.908,
    melting_point: 1728.0,
    boiling_point: 3186.0,
    valence: 2,
    magnetic_moment: 0.61,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Smooth conductive tone, chorus",
    signature_fx: "Chorus, plate reverb",
    human_feel: "Smooth pads, clean leads",
    orchestral_color: "Violin, sul tasto, mid",
};

/// Copper (Z=29)
pub const COPPER: ElementSpec = ElementSpec {
    atomic_number: 29,
    symbol: "Cu",
    name: "Copper",
    category: ElementCategory::DBlock,
    group: 11,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 63.546,
    electronegativity: 1.90,
    ionization_energy: 7.726,
    density: 8.96,
    melting_point: 1357.77,
    boiling_point: 2835.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Warm conductive tone, chorus, analog delay",
    signature_fx: "Chorus, analog delay",
    human_feel: "Soul/R&B chords, smooth leads",
    orchestral_color: "French horn, legato, mid",
};

/// Zinc (Z=30)
pub const ZINC: ElementSpec = ElementSpec {
    atomic_number: 30,
    symbol: "Zn",
    name: "Zinc",
    category: ElementCategory::DBlock,
    group: 12,
    period: 4,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 65.38,
    electronegativity: 1.65,
    ionization_energy: 9.394,
    density: 7.134,
    melting_point: 692.68,
    boiling_point: 1180.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Bright light metal ping, short delay",
    signature_fx: "Short delay, reverb",
    human_feel: "Bright accents, light percussion",
    orchestral_color: "Triangle, bright, high",
};

/// Gallium (Z=31)
pub const GALLIUM: ElementSpec = ElementSpec {
    atomic_number: 31,
    symbol: "Ga",
    name: "Gallium",
    category: ElementCategory::PBlock,
    group: 13,
    period: 4,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 69.723,
    electronegativity: 1.81,
    ionization_energy: 5.999,
    density: 5.91,
    melting_point: 302.91,
    boiling_point: 2477.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Soft metallic tone, liquid feel, chorus",
    signature_fx: "Chorus, gentle delay",
    human_feel: "Smooth leads, glossy textures",
    orchestral_color: "Glass harp, soft, high",
};

/// Germanium (Z=32)
pub const GERMANIUM: ElementSpec = ElementSpec {
    atomic_number: 32,
    symbol: "Ge",
    name: "Germanium",
    category: ElementCategory::PBlock,
    group: 14,
    period: 4,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 72.630,
    electronegativity: 2.01,
    ionization_energy: 7.900,
    density: 5.323,
    melting_point: 1211.40,
    boiling_point: 3106.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Warm semiconductor tone, slightly gritty, chorus",
    signature_fx: "Chorus, analog delay",
    human_feel: "Vintage synth leads, warm bass",
    orchestral_color: "Warm strings, vintage, mid",
};

/// Arsenic (Z=33)
pub const ARSENIC: ElementSpec = ElementSpec {
    atomic_number: 33,
    symbol: "As",
    name: "Arsenic",
    category: ElementCategory::PBlock,
    group: 15,
    period: 4,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 74.922,
    electronegativity: 2.18,
    ionization_energy: 9.789,
    density: 5.727,
    melting_point: 1090.0,
    boiling_point: 887.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Sharp toxic bite, distortion, resonant filter",
    signature_fx: "Distortion, filter sweep",
    human_feel: "Edgy leads, industrial sequences",
    orchestral_color: "Muted trumpet, sforzando, mid",
};

/// Selenium (Z=34)
pub const SELENIUM: ElementSpec = ElementSpec {
    atomic_number: 34,
    symbol: "Se",
    name: "Selenium",
    category: ElementCategory::PBlock,
    group: 16,
    period: 4,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 78.971,
    electronegativity: 2.55,
    ionization_energy: 9.752,
    density: 4.81,
    melting_point: 494.0,
    boiling_point: 958.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Glassy photo-reactive tone, delay, chorus",
    signature_fx: "Delay, light chorus",
    human_feel: "Bright leads, shimmering tops",
    orchestral_color: "Glass harp, bright, high",
};

/// Bromine (Z=35)
pub const BROMINE: ElementSpec = ElementSpec {
    atomic_number: 35,
    symbol: "Br",
    name: "Bromine",
    category: ElementCategory::PBlock,
    group: 17,
    period: 4,
    block: 'p',
    state_at_stp: PhysicalState::Liquid,
    atomic_mass: 79.904,
    electronegativity: 2.96,
    ionization_energy: 11.814,
    density: 3.1028,
    melting_point: 265.8,
    boiling_point: 332.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Darker heavier stab, distortion, chorus",
    signature_fx: "Distortion, chorus",
    human_feel: "Heavy stabs, dark EDM",
    orchestral_color: "Low brass, sforzando, low",
};

/// Krypton (Z=36)
pub const KRYPTON: ElementSpec = ElementSpec {
    atomic_number: 36,
    symbol: "Kr",
    name: "Krypton",
    category: ElementCategory::PBlock,
    group: 18,
    period: 4,
    block: 'p',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 83.798,
    electronegativity: 0.0,
    ionization_energy: 14.000,
    density: 3.749,
    melting_point: 115.78,
    boiling_point: 119.93,
    valence: 0,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Green,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Bright noble glow, shimmer, delay",
    signature_fx: "Shimmer reverb, delay",
    human_feel: "Sparkly leads, wide pads",
    orchestral_color: "Violin harmonics, bright, high",
};

// ============================================================================
// Period 5: Rb–Xe
// ============================================================================

/// Rubidium (Z=37)
pub const RUBIDIUM: ElementSpec = ElementSpec {
    atomic_number: 37,
    symbol: "Rb",
    name: "Rubidium",
    category: ElementCategory::SBlock,
    group: 1,
    period: 5,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 85.468,
    electronegativity: 0.82,
    ionization_energy: 4.177,
    density: 1.532,
    melting_point: 312.45,
    boiling_point: 961.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Crimson,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Deeper pluck, warmer midrange, chorus shimmer",
    signature_fx: "Plate reverb, light chorus",
    human_feel: "Retro synth bass, warm arpeggios",
    orchestral_color: "Cello pizzicato, mid register",
};

/// Strontium (Z=38)
pub const STRONTIUM: ElementSpec = ElementSpec {
    atomic_number: 38,
    symbol: "Sr",
    name: "Strontium",
    category: ElementCategory::SBlock,
    group: 2,
    period: 5,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 87.62,
    electronegativity: 0.95,
    ionization_energy: 5.695,
    density: 2.64,
    melting_point: 1050.0,
    boiling_point: 1655.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Crimson,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Warmer mallet, longer ring, plate tail",
    signature_fx: "Plate reverb",
    human_feel: "Tonal percussion, marimba lines",
    orchestral_color: "Marimba, soft mallet, mid",
};

/// Yttrium (Z=39)
pub const YTTRIUM: ElementSpec = ElementSpec {
    atomic_number: 39,
    symbol: "Y",
    name: "Yttrium",
    category: ElementCategory::DBlock,
    group: 3,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 88.906,
    electronegativity: 1.22,
    ionization_energy: 6.217,
    density: 4.472,
    melting_point: 1799.0,
    boiling_point: 3609.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Soft rare-earth pad, warm formant",
    signature_fx: "Plate reverb",
    human_feel: "Warm pads, gentle leads",
    orchestral_color: "Viola sul tasto, mid",
};

/// Zirconium (Z=40)
pub const ZIRCONIUM: ElementSpec = ElementSpec {
    atomic_number: 40,
    symbol: "Zr",
    name: "Zirconium",
    category: ElementCategory::DBlock,
    group: 4,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 91.224,
    electronegativity: 1.33,
    ionization_energy: 6.634,
    density: 6.52,
    melting_point: 2128.0,
    boiling_point: 4682.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Hard refractory metal clang",
    signature_fx: "Convolution reverb",
    human_feel: "Heavy hits, industrial",
    orchestral_color: "Anvil, struck, mid",
};

/// Niobium (Z=41)
pub const NIOBIUM: ElementSpec = ElementSpec {
    atomic_number: 41,
    symbol: "Nb",
    name: "Niobium",
    category: ElementCategory::DBlock,
    group: 5,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 92.906,
    electronegativity: 1.6,
    ionization_energy: 6.759,
    density: 8.57,
    melting_point: 2750.0,
    boiling_point: 5017.0,
    valence: 5,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Superconducting smooth tone, chorus",
    signature_fx: "Chorus, delay",
    human_feel: "Smooth leads, modern pads",
    orchestral_color: "Muted trumpet, legato, mid",
};

/// Molybdenum (Z=42)
pub const MOLYBDENUM: ElementSpec = ElementSpec {
    atomic_number: 42,
    symbol: "Mo",
    name: "Molybdenum",
    category: ElementCategory::DBlock,
    group: 6,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 95.95,
    electronegativity: 2.16,
    ionization_energy: 7.092,
    density: 10.28,
    melting_point: 2896.0,
    boiling_point: 4912.0,
    valence: 6,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Strong metallic ring, delay",
    signature_fx: "Plate reverb, delay",
    human_feel: "Bright leads, metallic arps",
    orchestral_color: "Muted horn, trill, mid",
};

/// Technetium (Z=43) — Synthetic, radioactive
pub const TECHNETIUM: ElementSpec = ElementSpec {
    atomic_number: 43,
    symbol: "Tc",
    name: "Technetium",
    category: ElementCategory::DBlock,
    group: 7,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 98.0,
    electronegativity: 1.9,
    ionization_energy: 7.28,
    density: 11.5,
    melting_point: 2430.0,
    boiling_point: 4538.0,
    valence: 7,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 4.2e6 * 365.25 * 24.0 * 3600.0, // 4.2 million years in seconds
    dual_mode: false,
    sound_description: "Radioactive unstable metal tone, granular",
    signature_fx: "Granular, distortion",
    human_feel: "Unstable FX, experimental",
    orchestral_color: "Prepared piano, muted",
};

/// Ruthenium (Z=44)
pub const RUTHENIUM: ElementSpec = ElementSpec {
    atomic_number: 44,
    symbol: "Ru",
    name: "Ruthenium",
    category: ElementCategory::DBlock,
    group: 8,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 101.07,
    electronegativity: 2.2,
    ionization_energy: 7.361,
    density: 12.45,
    melting_point: 2607.0,
    boiling_point: 4423.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Hard bright metal clang, shimmer",
    signature_fx: "Shimmer reverb",
    human_feel: "Bright hits, sparkly leads",
    orchestral_color: "Bright trumpet, staccato, high",
};

/// Rhodium (Z=45)
pub const RHODIUM: ElementSpec = ElementSpec {
    atomic_number: 45,
    symbol: "Rh",
    name: "Rhodium",
    category: ElementCategory::DBlock,
    group: 9,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 102.91,
    electronegativity: 2.28,
    ionization_energy: 7.459,
    density: 12.41,
    melting_point: 2237.0,
    boiling_point: 3968.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Silver,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Reflective bright metal, plate",
    signature_fx: "Plate reverb, chorus",
    human_feel: "Shiny leads, polished pads",
    orchestral_color: "Muted trumpet, legato, high",
};

/// Palladium (Z=46)
pub const PALLADIUM: ElementSpec = ElementSpec {
    atomic_number: 46,
    symbol: "Pd",
    name: "Palladium",
    category: ElementCategory::DBlock,
    group: 10,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 106.42,
    electronegativity: 2.20,
    ionization_energy: 8.337,
    density: 12.023,
    melting_point: 1828.05,
    boiling_point: 3236.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Soft catalytic smooth tone, gentle delay",
    signature_fx: "Chorus, gentle delay",
    human_feel: "Smooth pads, ambient",
    orchestral_color: "Viola, sul tasto, mid-low",
};

/// Silver (Z=47)
pub const SILVER: ElementSpec = ElementSpec {
    atomic_number: 47,
    symbol: "Ag",
    name: "Silver",
    category: ElementCategory::DBlock,
    group: 11,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 107.87,
    electronegativity: 1.93,
    ionization_energy: 7.576,
    density: 10.49,
    melting_point: 1234.93,
    boiling_point: 2435.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Silver,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Bright shimmering bell, shimmer reverb",
    signature_fx: "Shimmer reverb",
    human_feel: "High melodies, sparkly tops",
    orchestral_color: "Violin harmonics, tremolo, high",
};

/// Cadmium (Z=48)
pub const CADMIUM: ElementSpec = ElementSpec {
    atomic_number: 48,
    symbol: "Cd",
    name: "Cadmium",
    category: ElementCategory::DBlock,
    group: 12,
    period: 5,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 112.41,
    electronegativity: 1.69,
    ionization_energy: 8.994,
    density: 8.65,
    melting_point: 594.22,
    boiling_point: 1040.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Soft toxic metallic tone, low-pass, saturation",
    signature_fx: "Low-pass, saturation",
    human_feel: "Dark pads, moody beds",
    orchestral_color: "Muted trombone, sordino, low",
};

/// Indium (Z=49)
pub const INDIUM: ElementSpec = ElementSpec {
    atomic_number: 49,
    symbol: "In",
    name: "Indium",
    category: ElementCategory::PBlock,
    group: 13,
    period: 5,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 114.82,
    electronegativity: 1.78,
    ionization_energy: 5.786,
    density: 7.31,
    melting_point: 429.75,
    boiling_point: 2345.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Warm metallic pad, soft transients, plate",
    signature_fx: "Plate reverb",
    human_feel: "Warm pads, ambient layers",
    orchestral_color: "Warm strings, sul tasto, mid",
};

/// Tin (Z=50)
pub const TIN: ElementSpec = ElementSpec {
    atomic_number: 50,
    symbol: "Sn",
    name: "Tin",
    category: ElementCategory::PBlock,
    group: 14,
    period: 5,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 118.71,
    electronegativity: 1.96,
    ionization_energy: 7.344,
    density: 7.265,
    melting_point: 505.08,
    boiling_point: 2875.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Metallic warm tone, plucky, plate",
    signature_fx: "Plate reverb",
    human_feel: "Bright plucks, retro leads",
    orchestral_color: "Pizzicato strings, bright, mid",
};

/// Antimony (Z=51)
pub const ANTIMONY: ElementSpec = ElementSpec {
    atomic_number: 51,
    symbol: "Sb",
    name: "Antimony",
    category: ElementCategory::PBlock,
    group: 15,
    period: 5,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 121.76,
    electronegativity: 2.05,
    ionization_energy: 8.608,
    density: 6.697,
    melting_point: 903.78,
    boiling_point: 1860.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Metallic brittle tone, ring mod, delay",
    signature_fx: "Ring mod, delay",
    human_feel: "Stabs, metallic textures",
    orchestral_color: "Percussion, metallic, mid",
};

/// Tellurium (Z=52)
pub const TELLURIUM: ElementSpec = ElementSpec {
    atomic_number: 52,
    symbol: "Te",
    name: "Tellurium",
    category: ElementCategory::PBlock,
    group: 16,
    period: 5,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 127.60,
    electronegativity: 2.1,
    ionization_energy: 9.010,
    density: 6.24,
    melting_point: 722.66,
    boiling_point: 1261.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Dark metallic semiconductor, saturation, low-pass",
    signature_fx: "Saturation, low-pass",
    human_feel: "Dark bass, moody pads",
    orchestral_color: "Low strings, sordino, low",
};

/// Iodine (Z=53)
pub const IODINE: ElementSpec = ElementSpec {
    atomic_number: 53,
    symbol: "I",
    name: "Iodine",
    category: ElementCategory::PBlock,
    group: 17,
    period: 5,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 126.90,
    electronegativity: 2.66,
    ionization_energy: 10.451,
    density: 4.933,
    melting_point: 386.85,
    boiling_point: 457.4,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Violet,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Deep heavy halogen tone, saturation, reverb",
    signature_fx: "Saturation, reverb",
    human_feel: "Dark leads, cinematic hits",
    orchestral_color: "Low brass, sordino, low",
};

/// Xenon (Z=54)
pub const XENON: ElementSpec = ElementSpec {
    atomic_number: 54,
    symbol: "Xe",
    name: "Xenon",
    category: ElementCategory::PBlock,
    group: 18,
    period: 5,
    block: 'p',
    state_at_stp: PhysicalState::Gas,
    atomic_mass: 131.29,
    electronegativity: 0.0,
    ionization_energy: 12.130,
    density: 5.894,
    melting_point: 161.40,
    boiling_point: 165.05,
    valence: 0,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Blue,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Deep heavy noble drone, long reverb, low-pass",
    signature_fx: "Long reverb, low-pass",
    human_feel: "Deep ambient drones, cinematic",
    orchestral_color: "Low strings, sordino, low",
};

// ============================================================================
// Period 6: Cs–Rn
// ============================================================================

/// Cesium (Z=55)
pub const CESIUM: ElementSpec = ElementSpec {
    atomic_number: 55,
    symbol: "Cs",
    name: "Cesium",
    category: ElementCategory::SBlock,
    group: 1,
    period: 6,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 132.91,
    electronegativity: 0.79,
    ionization_energy: 3.894,
    density: 1.93,
    melting_point: 301.59,
    boiling_point: 944.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Violet,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Heavy warm pluck, slow decay, tape warmth",
    signature_fx: "Tape saturation, delay",
    human_feel: "Down-tempo bass, mellow hooks",
    orchestral_color: "Double bass pizzicato, low register",
};

/// Barium (Z=56)
pub const BARIUM: ElementSpec = ElementSpec {
    atomic_number: 56,
    symbol: "Ba",
    name: "Barium",
    category: ElementCategory::SBlock,
    group: 2,
    period: 6,
    block: 's',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 137.33,
    electronegativity: 0.89,
    ionization_energy: 5.212,
    density: 3.51,
    melting_point: 1000.0,
    boiling_point: 2118.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Orange,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Heavy mallet, deep fundamental, convolution tail",
    signature_fx: "Convolution reverb",
    human_feel: "Low percussion, impact hits",
    orchestral_color: "Timpani, hard mallet, low",
};

/// Lanthanum (Z=57)
pub const LANTHANUM: ElementSpec = ElementSpec {
    atomic_number: 57,
    symbol: "La",
    name: "Lanthanum",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 138.91,
    electronegativity: 1.10,
    ionization_energy: 5.577,
    density: 6.162,
    melting_point: 1193.0,
    boiling_point: 3737.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Soft rare-earth pad, warm low-mid formant",
    signature_fx: "Plate reverb",
    human_feel: "Warm pads, gentle leads",
    orchestral_color: "Cello sul tasto, mid-low",
};

/// Cerium (Z=58)
pub const CERIUM: ElementSpec = ElementSpec {
    atomic_number: 58,
    symbol: "Ce",
    name: "Cerium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 140.12,
    electronegativity: 1.12,
    ionization_energy: 5.539,
    density: 6.770,
    melting_point: 1068.0,
    boiling_point: 3716.0,
    valence: 3,
    magnetic_moment: 2.54,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Bright reactive rare-earth; fast formant sweep on attack",
    signature_fx: "Chorus, delay",
    human_feel: "Reactive leads, shimmering textures",
    orchestral_color: "Violin harmonics, tremolo, high",
};

/// Praseodymium (Z=59)
pub const PRASEODYMIUM: ElementSpec = ElementSpec {
    atomic_number: 59,
    symbol: "Pr",
    name: "Praseodymium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 140.91,
    electronegativity: 1.13,
    ionization_energy: 5.473,
    density: 6.77,
    melting_point: 1208.0,
    boiling_point: 3793.0,
    valence: 3,
    magnetic_moment: 3.58,
    emission_color: EmissionColor::Green,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Greenish rare-earth; upper-mid formant peak",
    signature_fx: "Delay, shimmer",
    human_feel: "Colorful leads, glassy pads",
    orchestral_color: "Flute, upper-mid, bright",
};

/// Neodymium (Z=60)
pub const NEODYMIUM: ElementSpec = ElementSpec {
    atomic_number: 60,
    symbol: "Nd",
    name: "Neodymium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 144.24,
    electronegativity: 1.14,
    ionization_energy: 5.525,
    density: 7.01,
    melting_point: 1297.0,
    boiling_point: 3347.0,
    valence: 3,
    magnetic_moment: 3.62,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Magnetic focused tone; pitch glide toward nearest harmonic",
    signature_fx: "Chorus, plate reverb",
    human_feel: "Focused leads, pulled resonance",
    orchestral_color: "Viola, portamento, mid",
};

/// Promethium (Z=61) — Synthetic, radioactive
pub const PROMETHIUM: ElementSpec = ElementSpec {
    atomic_number: 61,
    symbol: "Pm",
    name: "Promethium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 145.0,
    electronegativity: 1.13,
    ionization_energy: 5.58,
    density: 7.26,
    melting_point: 1315.0,
    boiling_point: 3273.0,
    valence: 3,
    magnetic_moment: 2.7,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 17.7 * 365.25 * 24.0 * 3600.0, // 17.7 years in seconds
    dual_mode: false,
    sound_description: "Radioactive rare; granular instability and pitch drift",
    signature_fx: "Granular, distortion",
    human_feel: "Unstable FX, experimental beds",
    orchestral_color: "Prepared piano, muted strings",
};

/// Samarium (Z=62)
pub const SAMARIUM: ElementSpec = ElementSpec {
    atomic_number: 62,
    symbol: "Sm",
    name: "Samarium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 150.36,
    electronegativity: 1.17,
    ionization_energy: 5.644,
    density: 7.52,
    melting_point: 1345.0,
    boiling_point: 2067.0,
    valence: 2,
    magnetic_moment: 1.55,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Warm dark rare-earth; slow filter movement",
    signature_fx: "Plate reverb, saturation",
    human_feel: "Moody beds, evolving pads",
    orchestral_color: "Low cellos, con sordino",
};

/// Europium (Z=63)
pub const EUROPIUM: ElementSpec = ElementSpec {
    atomic_number: 63,
    symbol: "Eu",
    name: "Europium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 151.96,
    electronegativity: 1.2,
    ionization_energy: 5.670,
    density: 5.244,
    melting_point: 1099.0,
    boiling_point: 1802.0,
    valence: 2,
    magnetic_moment: 3.45,
    emission_color: EmissionColor::Red,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Red-glowing rare-earth; shimmering low-mid formant",
    signature_fx: "Shimmer reverb",
    human_feel: "Glowing leads, formant shimmer",
    orchestral_color: "Cello harmonics, tremolo",
};

/// Gadolinium (Z=64)
pub const GADOLINIUM: ElementSpec = ElementSpec {
    atomic_number: 64,
    symbol: "Gd",
    name: "Gadolinium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 157.25,
    electronegativity: 1.20,
    ionization_energy: 6.150,
    density: 7.90,
    melting_point: 1585.0,
    boiling_point: 3546.0,
    valence: 3,
    magnetic_moment: 7.94,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Strong magnetic; deep resonance and slow glide",
    signature_fx: "Chorus, reverb",
    human_feel: "Cinematic pads, magnetic pull",
    orchestral_color: "Low brass, stopped horn",
};

/// Terbium (Z=65)
pub const TERBIUM: ElementSpec = ElementSpec {
    atomic_number: 65,
    symbol: "Tb",
    name: "Terbium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 158.93,
    electronegativity: 1.10,
    ionization_energy: 5.864,
    density: 8.23,
    melting_point: 1629.0,
    boiling_point: 3503.0,
    valence: 3,
    magnetic_moment: 9.72,
    emission_color: EmissionColor::Green,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Green-glowing; bright spectral peak and fast LFO",
    signature_fx: "Shimmer reverb, delay",
    human_feel: "Sparkly leads, bright arps",
    orchestral_color: "Piccolo, flutter, high",
};

/// Dysprosium (Z=66)
pub const DYSPROSIUM: ElementSpec = ElementSpec {
    atomic_number: 66,
    symbol: "Dy",
    name: "Dysprosium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 162.50,
    electronegativity: 1.22,
    ionization_energy: 5.939,
    density: 8.55,
    melting_point: 1680.0,
    boiling_point: 2840.0,
    valence: 3,
    magnetic_moment: 10.65,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Heavy magnetic; dark low resonance",
    signature_fx: "Saturation, low-pass",
    human_feel: "Heavy beds, dark drones",
    orchestral_color: "Contrabass, sul ponticello, low",
};

/// Holmium (Z=67)
pub const HOLMIUM: ElementSpec = ElementSpec {
    atomic_number: 67,
    symbol: "Ho",
    name: "Holmium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 164.93,
    electronegativity: 1.23,
    ionization_energy: 6.022,
    density: 8.79,
    melting_point: 1734.0,
    boiling_point: 2993.0,
    valence: 3,
    magnetic_moment: 10.6,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Highest magnetic strength; extreme resonance/pull",
    signature_fx: "Delay, chorus",
    human_feel: "Attracted resonance, tight leads",
    orchestral_color: "Glass harp, extreme resonance",
};

/// Erbium (Z=68)
pub const ERBIUM: ElementSpec = ElementSpec {
    atomic_number: 68,
    symbol: "Er",
    name: "Erbium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 167.26,
    electronegativity: 1.24,
    ionization_energy: 6.108,
    density: 9.07,
    melting_point: 1802.0,
    boiling_point: 3141.0,
    valence: 3,
    magnetic_moment: 9.5,
    emission_color: EmissionColor::Pink,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Pink-glowing; soft formant shimmer",
    signature_fx: "Shimmer reverb",
    human_feel: "Pink pads, gentle leads",
    orchestral_color: "Violin, soft tremolo, high",
};

/// Thulium (Z=69)
pub const THULIUM: ElementSpec = ElementSpec {
    atomic_number: 69,
    symbol: "Tm",
    name: "Thulium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 168.93,
    electronegativity: 1.25,
    ionization_energy: 6.184,
    density: 9.32,
    melting_point: 1818.0,
    boiling_point: 2223.0,
    valence: 3,
    magnetic_moment: 7.14,
    emission_color: EmissionColor::Blue,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Blue-glowing; cool airy spectral shift",
    signature_fx: "Delay, reverb",
    human_feel: "Cool pads, airy leads",
    orchestral_color: "Flute, airy, high",
};

/// Ytterbium (Z=70)
pub const YTTERBIUM: ElementSpec = ElementSpec {
    atomic_number: 70,
    symbol: "Yb",
    name: "Ytterbium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 173.05,
    electronegativity: 1.1,
    ionization_energy: 6.254,
    density: 6.90,
    melting_point: 1097.0,
    boiling_point: 1469.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Soft heavy rare-earth; slow decay, warm saturation",
    signature_fx: "Plate reverb, saturation",
    human_feel: "Soft pads, warm beds",
    orchestral_color: "Viola, sul tasto, low-mid",
};

/// Lutetium (Z=71)
pub const LUTETIUM: ElementSpec = ElementSpec {
    atomic_number: 71,
    symbol: "Lu",
    name: "Lutetium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 6,
    block: 'f',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 174.97,
    electronegativity: 1.27,
    ionization_energy: 5.426,
    density: 9.84,
    melting_point: 1925.0,
    boiling_point: 3675.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Densest lanthanide; polished top end, tight harmonics",
    signature_fx: "Shimmer reverb",
    human_feel: "Polished leads, dense top end",
    orchestral_color: "Violin, sul ponticello, high",
};

/// Hafnium (Z=72)
pub const HAFNIUM: ElementSpec = ElementSpec {
    atomic_number: 72,
    symbol: "Hf",
    name: "Hafnium",
    category: ElementCategory::DBlock,
    group: 4,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 178.49,
    electronegativity: 1.3,
    ionization_energy: 6.825,
    density: 13.31,
    melting_point: 2506.0,
    boiling_point: 4876.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Heavy refractory metal, dense",
    signature_fx: "Convolution reverb",
    human_feel: "Heavy hits, cinematic",
    orchestral_color: "Low gong, struck, low",
};

/// Tantalum (Z=73)
pub const TANTALUM: ElementSpec = ElementSpec {
    atomic_number: 73,
    symbol: "Ta",
    name: "Tantalum",
    category: ElementCategory::DBlock,
    group: 5,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 180.95,
    electronegativity: 1.5,
    ionization_energy: 7.550,
    density: 16.69,
    melting_point: 3290.0,
    boiling_point: 5731.0,
    valence: 5,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Dense hard metal, saturated",
    signature_fx: "Saturation, delay",
    human_feel: "Heavy stabs, industrial",
    orchestral_color: "Low trombone, sforzando, low",
};

/// Tungsten (Z=74)
pub const TUNGSTEN: ElementSpec = ElementSpec {
    atomic_number: 74,
    symbol: "W",
    name: "Tungsten",
    category: ElementCategory::DBlock,
    group: 6,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 183.84,
    electronegativity: 2.36,
    ionization_energy: 7.864,
    density: 19.25,
    melting_point: 3695.0,
    boiling_point: 6203.0,
    valence: 6,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Very heavy hard metal clang, long reverb",
    signature_fx: "Distortion, long reverb",
    human_feel: "Impact hits, metal riffs",
    orchestral_color: "Low tuba, sforzando, low",
};

/// Rhenium (Z=75)
pub const RHENIUM: ElementSpec = ElementSpec {
    atomic_number: 75,
    symbol: "Re",
    name: "Rhenium",
    category: ElementCategory::DBlock,
    group: 7,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 186.21,
    electronegativity: 1.9,
    ionization_energy: 7.834,
    density: 21.02,
    melting_point: 3459.0,
    boiling_point: 5869.0,
    valence: 7,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Rare bright metal tone, shimmer",
    signature_fx: "Shimmer reverb, delay",
    human_feel: "Bright leads, rare textures",
    orchestral_color: "Bright trumpet, muted, high",
};

/// Osmium (Z=76)
pub const OSMIUM: ElementSpec = ElementSpec {
    atomic_number: 76,
    symbol: "Os",
    name: "Osmium",
    category: ElementCategory::DBlock,
    group: 8,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 190.23,
    electronegativity: 2.2,
    ionization_energy: 8.438,
    density: 22.59,
    melting_point: 3306.0,
    boiling_point: 5285.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Densest heaviest metal clang, sub bass",
    signature_fx: "Distortion, sub bass",
    human_feel: "Extreme low impacts",
    orchestral_color: "Low gong, struck, low",
};

/// Iridium (Z=77)
pub const IRIDIUM: ElementSpec = ElementSpec {
    atomic_number: 77,
    symbol: "Ir",
    name: "Iridium",
    category: ElementCategory::DBlock,
    group: 9,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 192.22,
    electronegativity: 2.2,
    ionization_energy: 8.967,
    density: 22.56,
    melting_point: 2719.0,
    boiling_point: 4701.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Hard bright corrosion-proof, shimmer",
    signature_fx: "Shimmer reverb",
    human_feel: "Bright leads, polished hits",
    orchestral_color: "Bright trumpet, sforzando, high",
};

/// Platinum (Z=78)
pub const PLATINUM: ElementSpec = ElementSpec {
    atomic_number: 78,
    symbol: "Pt",
    name: "Platinum",
    category: ElementCategory::DBlock,
    group: 10,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 195.08,
    electronegativity: 2.28,
    ionization_energy: 8.959,
    density: 21.45,
    melting_point: 2041.4,
    boiling_point: 4098.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Precious smooth metal tone, plate",
    signature_fx: "Plate reverb, chorus",
    human_feel: "Lush pads, premium feel",
    orchestral_color: "Cello, sul tasto, mid",
};

/// Gold (Z=79)
pub const GOLD: ElementSpec = ElementSpec {
    atomic_number: 79,
    symbol: "Au",
    name: "Gold",
    category: ElementCategory::DBlock,
    group: 11,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 196.97,
    electronegativity: 2.54,
    ionization_energy: 9.226,
    density: 19.32,
    melting_point: 1337.33,
    boiling_point: 3129.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Gold,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Rich golden pad, plate reverb, chorus",
    signature_fx: "Plate reverb, chorus",
    human_feel: "Lush pads, luxury/cinematic",
    orchestral_color: "Cello, sul tasto, warm mid",
};

/// Mercury (Z=80)
pub const MERCURY: ElementSpec = ElementSpec {
    atomic_number: 80,
    symbol: "Hg",
    name: "Mercury",
    category: ElementCategory::DBlock,
    group: 12,
    period: 6,
    block: 'd',
    state_at_stp: PhysicalState::Liquid,
    atomic_mass: 200.59,
    electronegativity: 2.00,
    ionization_energy: 10.438,
    density: 13.534,
    melting_point: 234.32,
    boiling_point: 629.88,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::Blue,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Flowing liquid glide, phaser, flanger",
    signature_fx: "Phaser, flanger",
    human_feel: "Portamento leads, smooth bass",
    orchestral_color: "Glissando strings, portamento",
};

/// Thallium (Z=81)
pub const THALLIUM: ElementSpec = ElementSpec {
    atomic_number: 81,
    symbol: "Tl",
    name: "Thallium",
    category: ElementCategory::PBlock,
    group: 13,
    period: 6,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 204.38,
    electronegativity: 1.62,
    ionization_energy: 6.108,
    density: 11.85,
    melting_point: 577.0,
    boiling_point: 1746.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Dark metallic drone, heavy, saturation",
    signature_fx: "Saturation, low-pass",
    human_feel: "Dark pads, moody beds",
    orchestral_color: "Low strings, sordino, low",
};

/// Lead (Z=82)
pub const LEAD: ElementSpec = ElementSpec {
    atomic_number: 82,
    symbol: "Pb",
    name: "Lead",
    category: ElementCategory::PBlock,
    group: 14,
    period: 6,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 207.2,
    electronegativity: 2.33,
    ionization_energy: 7.417,
    density: 11.34,
    melting_point: 600.61,
    boiling_point: 2022.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Heavy dark bass, saturation, low-pass",
    signature_fx: "Saturation, low-pass",
    human_feel: "Sub bass, dark trap/hip-hop",
    orchestral_color: "Contrabass, sul ponticello, low",
};

/// Bismuth (Z=83)
pub const BISMUTH: ElementSpec = ElementSpec {
    atomic_number: 83,
    symbol: "Bi",
    name: "Bismuth",
    category: ElementCategory::PBlock,
    group: 15,
    period: 6,
    block: 'p',
    state_at_stp: PhysicalState::Solid,
    atomic_mass: 208.98,
    electronegativity: 2.02,
    ionization_energy: 7.286,
    density: 9.78,
    melting_point: 544.7,
    boiling_point: 1837.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: false,
    half_life: f64::NAN,
    dual_mode: false,
    sound_description: "Iridescent crystalline pad, shimmer, chorus",
    signature_fx: "Shimmer reverb, chorus",
    human_feel: "Shimmering pads, colorful leads",
    orchestral_color: "Harp harmonics, bright, high",
};

/// Polonium (Z=84) — Radioactive
pub const POLONIUM: ElementSpec = ElementSpec {
    atomic_number: 84,
    symbol: "Po",
    name: "Polonium",
    category: ElementCategory::PBlock,
    group: 16,
    period: 6,
    block: 'p',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 209.0,
    electronegativity: 2.0,
    ionization_energy: 8.417,
    density: 9.196,
    melting_point: 527.0,
    boiling_point: 1235.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 138.376 * 24.0 * 3600.0, // 138.376 days in seconds
    dual_mode: false,
    sound_description: "Radioactive unstable drone, granular, long tail",
    signature_fx: "Granular, long tail",
    human_feel: "Horror/sci-fi tension, decay",
    orchestral_color: "Bowed tam-tam, low",
};

/// Astatine (Z=85) — Radioactive
pub const ASTATINE: ElementSpec = ElementSpec {
    atomic_number: 85,
    symbol: "At",
    name: "Astatine",
    category: ElementCategory::PBlock,
    group: 17,
    period: 6,
    block: 'p',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 210.0,
    electronegativity: 2.2,
    ionization_energy: 9.318,
    density: 0.0,
    melting_point: 575.0,
    boiling_point: 610.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 8.1 * 3600.0, // 8.1 hours in seconds
    dual_mode: false,
    sound_description: "Rarest unstable sharp tone, granular, distortion",
    signature_fx: "Granular, distortion",
    human_feel: "Rare unstable FX, horror",
    orchestral_color: "Prepared piano, clusters",
};

/// Radon (Z=86) — Radioactive gas
pub const RADON: ElementSpec = ElementSpec {
    atomic_number: 86,
    symbol: "Rn",
    name: "Radon",
    category: ElementCategory::PBlock,
    group: 18,
    period: 6,
    block: 'p',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 222.0,
    electronegativity: 0.0,
    ionization_energy: 10.749,
    density: 9.73,
    melting_point: 202.0,
    boiling_point: 211.5,
    valence: 0,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 3.8235 * 24.0 * 3600.0, // 3.8235 days in seconds
    dual_mode: false,
    sound_description: "Dark radioactive noble drone, granular, long tail",
    signature_fx: "Granular, long tail",
    human_feel: "Dark ambient, tension beds",
    orchestral_color: "Bowed tam-tam, low",
};

// ============================================================================
// Period 7: Fr–Pu
// ============================================================================

/// Francium (Z=87) — Radioactive
pub const FRANCIUM: ElementSpec = ElementSpec {
    atomic_number: 87,
    symbol: "Fr",
    name: "Francium",
    category: ElementCategory::SBlock,
    group: 1,
    period: 7,
    block: 's',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 223.0,
    electronegativity: 0.7,
    ionization_energy: 4.073,
    density: 0.0,
    melting_point: 300.0,
    boiling_point: 950.0,
    valence: 1,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 22.0 * 60.0, // 22 minutes in seconds
    dual_mode: false,
    sound_description: "Darkest, heaviest alkali pluck, saturated low-end",
    signature_fx: "Saturation, long plate",
    human_feel: "Rare unstable low-end stabs",
    orchestral_color: "Contrabass, col legno, low",
};

/// Radium (Z=88) — Radioactive
pub const RADIUM: ElementSpec = ElementSpec {
    atomic_number: 88,
    symbol: "Ra",
    name: "Radium",
    category: ElementCategory::SBlock,
    group: 2,
    period: 7,
    block: 's',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 226.0,
    electronegativity: 0.9,
    ionization_energy: 5.279,
    density: 5.5,
    melting_point: 973.0,
    boiling_point: 2010.0,
    valence: 2,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 1600.0 * 365.25 * 24.0 * 3600.0, // 1600 years in seconds
    dual_mode: false,
    sound_description: "Dark long-decaying mallet, saturated tail",
    signature_fx: "Long reverb tail, saturation",
    human_feel: "Ominous percussion",
    orchestral_color: "Bowed tam-tam, low",
};

/// Actinium (Z=89) — Radioactive
pub const ACTINIUM: ElementSpec = ElementSpec {
    atomic_number: 89,
    symbol: "Ac",
    name: "Actinium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 7,
    block: 'f',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 227.0,
    electronegativity: 1.1,
    ionization_energy: 5.17,
    density: 10.07,
    melting_point: 1323.0,
    boiling_point: 3471.0,
    valence: 3,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 21.772 * 365.25 * 24.0 * 3600.0, // 21.772 years in seconds
    dual_mode: false,
    sound_description: "Soft radioactive glow, warm pad, gentle delay",
    signature_fx: "Reverb, gentle delay",
    human_feel: "Warm ambient, soft drones",
    orchestral_color: "Double bass, sul tasto, low",
};

/// Thorium (Z=90) — Radioactive
pub const THORIUM: ElementSpec = ElementSpec {
    atomic_number: 90,
    symbol: "Th",
    name: "Thorium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 7,
    block: 'f',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 232.04,
    electronegativity: 1.3,
    ionization_energy: 6.307,
    density: 11.72,
    melting_point: 2023.0,
    boiling_point: 5061.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 1.405e10 * 365.25 * 24.0 * 3600.0, // 14.05 billion years in seconds
    dual_mode: false,
    sound_description: "Heavy radioactive metal, warm; slow decay",
    signature_fx: "Saturation, long reverb",
    human_feel: "Heavy drones, cinematic weight",
    orchestral_color: "Low brass, sordino, low",
};

/// Protactinium (Z=91) — Radioactive
pub const PROTACTINIUM: ElementSpec = ElementSpec {
    atomic_number: 91,
    symbol: "Pa",
    name: "Protactinium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 7,
    block: 'f',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 231.04,
    electronegativity: 1.5,
    ionization_energy: 5.89,
    density: 15.37,
    melting_point: 1841.0,
    boiling_point: 4300.0,
    valence: 5,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 32760.0 * 365.25 * 24.0 * 3600.0, // 32,760 years in seconds
    dual_mode: false,
    sound_description: "Rare unstable metal tone; granular drift",
    signature_fx: "Granular, delay",
    human_feel: "Experimental, unstable FX",
    orchestral_color: "Bowed tam-tam, low",
};

/// Uranium (Z=92) — Radioactive
pub const URANIUM: ElementSpec = ElementSpec {
    atomic_number: 92,
    symbol: "U",
    name: "Uranium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 7,
    block: 'f',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 238.03,
    electronegativity: 1.38,
    ionization_energy: 6.194,
    density: 19.1,
    melting_point: 1405.3,
    boiling_point: 4404.0,
    valence: 6,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 4.468e9 * 365.25 * 24.0 * 3600.0, // 4.468 billion years in seconds
    dual_mode: false,
    sound_description: "Rumbling decaying drone; long granular tail",
    signature_fx: "Granular, long reverb tail",
    human_feel: "Dark cinematic, tension",
    orchestral_color: "Contrabass, col legno, low",
};

/// Neptunium (Z=93) — Radioactive
pub const NEPTUNIUM: ElementSpec = ElementSpec {
    atomic_number: 93,
    symbol: "Np",
    name: "Neptunium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 7,
    block: 'f',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 237.0,
    electronegativity: 1.36,
    ionization_energy: 6.27,
    density: 20.45,
    melting_point: 917.0,
    boiling_point: 4273.0,
    valence: 5,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 2.144e6 * 365.25 * 24.0 * 3600.0, // 2.144 million years in seconds
    dual_mode: false,
    sound_description: "Synthetic unstable dark; pitch drift",
    signature_fx: "Distortion, granular",
    human_feel: "Dark sci-fi, unstable beds",
    orchestral_color: "Prepared piano, clusters",
};

/// Plutonium (Z=94) — Radioactive
pub const PLUTONIUM: ElementSpec = ElementSpec {
    atomic_number: 94,
    symbol: "Pu",
    name: "Plutonium",
    category: ElementCategory::FBlock,
    group: 3,
    period: 7,
    block: 'f',
    state_at_stp: PhysicalState::Synthetic,
    atomic_mass: 244.0,
    electronegativity: 1.28,
    ionization_energy: 6.06,
    density: 19.86,
    melting_point: 912.5,
    boiling_point: 3505.0,
    valence: 4,
    magnetic_moment: 0.0,
    emission_color: EmissionColor::None,
    is_radioactive: true,
    half_life: 8.08e7 * 365.25 * 24.0 * 3600.0, // 80.8 million years in seconds
    dual_mode: false,
    sound_description: "Dark unstable drone; granular + distortion",
    signature_fx: "Granular, distortion, long tail",
    human_feel: "Unstable risers, horror/sci-fi",
    orchestral_color: "Bowed tam-tam, extreme low",
};

// ============================================================================
// Array of all 94 element specs for registry construction
// ============================================================================

/// All 94 element specs in atomic number order (index 0 = H, index 93 = Pu)
pub const ALL_ELEMENTS: [&ElementSpec; 94] = [
    &HYDROGEN,
    &HELIUM,
    &LITHIUM,
    &BERYLLIUM,
    &BORON,
    &CARBON,
    &NITROGEN,
    &OXYGEN,
    &FLUORINE,
    &NEON,
    &SODIUM,
    &MAGNESIUM,
    &ALUMINIUM,
    &SILICON,
    &PHOSPHORUS,
    &SULFUR,
    &CHLORINE,
    &ARGON,
    &POTASSIUM,
    &CALCIUM,
    &SCANDIUM,
    &TITANIUM,
    &VANADIUM,
    &CHROMIUM,
    &MANGANESE,
    &IRON,
    &COBALT,
    &NICKEL,
    &COPPER,
    &ZINC,
    &GALLIUM,
    &GERMANIUM,
    &ARSENIC,
    &SELENIUM,
    &BROMINE,
    &KRYPTON,
    &RUBIDIUM,
    &STRONTIUM,
    &YTTRIUM,
    &ZIRCONIUM,
    &NIOBIUM,
    &MOLYBDENUM,
    &TECHNETIUM,
    &RUTHENIUM,
    &RHODIUM,
    &PALLADIUM,
    &SILVER,
    &CADMIUM,
    &INDIUM,
    &TIN,
    &ANTIMONY,
    &TELLURIUM,
    &IODINE,
    &XENON,
    &CESIUM,
    &BARIUM,
    &LANTHANUM,
    &CERIUM,
    &PRASEODYMIUM,
    &NEODYMIUM,
    &PROMETHIUM,
    &SAMARIUM,
    &EUROPIUM,
    &GADOLINIUM,
    &TERBIUM,
    &DYSPROSIUM,
    &HOLMIUM,
    &ERBIUM,
    &THULIUM,
    &YTTERBIUM,
    &LUTETIUM,
    &HAFNIUM,
    &TANTALUM,
    &TUNGSTEN,
    &RHENIUM,
    &OSMIUM,
    &IRIDIUM,
    &PLATINUM,
    &GOLD,
    &MERCURY,
    &THALLIUM,
    &LEAD,
    &BISMUTH,
    &POLONIUM,
    &ASTATINE,
    &RADON,
    &FRANCIUM,
    &RADIUM,
    &ACTINIUM,
    &THORIUM,
    &PROTACTINIUM,
    &URANIUM,
    &NEPTUNIUM,
    &PLUTONIUM,
];

/// Build the registry array at compile time
pub const fn build_registry() -> [Option<&'static ElementSpec>; 95] {
    let mut arr: [Option<&'static ElementSpec>; 95] = [None; 95];
    let mut i = 0;
    while i < 94 {
        arr[i + 1] = Some(ALL_ELEMENTS[i]);
        i += 1;
    }
    arr
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::elements::ElementRegistry;

    #[test]
    fn test_all_elements_count() {
        assert_eq!(ALL_ELEMENTS.len(), 94);
    }

    #[test]
    fn test_first_and_last() {
        assert_eq!(ALL_ELEMENTS[0].atomic_number, 1);
        assert_eq!(ALL_ELEMENTS[0].symbol, "H");
        assert_eq!(ALL_ELEMENTS[93].atomic_number, 94);
        assert_eq!(ALL_ELEMENTS[93].symbol, "Pu");
    }

    #[test]
    fn test_atomic_numbers_sequential() {
        for (i, spec) in ALL_ELEMENTS.iter().enumerate() {
            assert_eq!(spec.atomic_number, (i + 1) as u8);
        }
    }

    #[test]
    fn test_hydrogen_dual_mode() {
        const _: () = assert!(HYDROGEN.dual_mode);
        assert_eq!(HYDROGEN.atomic_number, 1);
    }

    /// Per-element regression test for Hydrogen (Z=1) — Task 028
    /// Verifies all ElementSpec fields against authoritative references.
    /// Sources: CIAAW (atomic_mass), Pauling (electronegativity), NIST ASD (ionization_energy, emission_color),
    /// CRC Handbook (density, melting_point, boiling_point), NUBASE2020 (is_radioactive, half_life).
    #[test]
    fn element_h_spec_is_verified() {
        // Identity and placement (AC-028-001)
        assert_eq!(HYDROGEN.atomic_number, 1);
        assert_eq!(HYDROGEN.symbol, "H");
        assert_eq!(HYDROGEN.name, "Hydrogen");
        assert_eq!(HYDROGEN.category, ElementCategory::SBlock);
        assert_eq!(HYDROGEN.group, 1);
        assert_eq!(HYDROGEN.period, 1);
        assert_eq!(HYDROGEN.block, 's');

        // Physical and chemical properties (AC-028-002)
        assert_eq!(HYDROGEN.state_at_stp, PhysicalState::Gas);
        // CIAAW standard atomic weight [1.00784, 1.00811]
        assert!((HYDROGEN.atomic_mass - 1.008).abs() < 0.005);
        // Pauling electronegativity
        assert!((HYDROGEN.electronegativity - 2.20).abs() < 0.01);
        // NIST ASD first ionization energy 13.5984 eV
        assert!((HYDROGEN.ionization_energy - 13.598).abs() < 0.01);
        // CRC Handbook: 0.08988 g/L at STP
        assert!((HYDROGEN.density - 0.0899).abs() < 0.0001);
        // CRC Handbook: 13.99 K
        assert!((HYDROGEN.melting_point - 13.99).abs() < 1.0);
        // CRC Handbook: 20.271 K
        assert!((HYDROGEN.boiling_point - 20.27).abs() < 1.0);
        assert_eq!(HYDROGEN.valence, 1);
        // Diamagnetic
        assert_eq!(HYDROGEN.magnetic_moment, 0.0);
        // NIST ASD: strongest emission lines in violet (Balmer series)
        assert_eq!(HYDROGEN.emission_color, EmissionColor::Violet);

        // State, radioactivity and dual mode (AC-028-003)
        let is_radioactive = HYDROGEN.is_radioactive;
        let half_life = HYDROGEN.half_life;
        let dual_mode = HYDROGEN.dual_mode;
        assert!(!is_radioactive); // Stable isotopes exist
        assert!(half_life.is_nan()); // Stable
        assert!(dual_mode); // Only Hydrogen

        // Sound-design fields (AC-028-004) — exact match with docs/elements.md
        assert_eq!(
            HYDROGEN.sound_description,
            "Airy high sine pad with sparse harmonics (alkali-like openness) and a bright, reactive halogen-like edge"
        );
        assert_eq!(HYDROGEN.signature_fx, "Shimmer reverb, high-pass");
        assert_eq!(
            HYDROGEN.human_feel,
            "Ethereal top-end layers, ambient beds, sharp transient accents (dual mode)"
        );
        assert_eq!(
            HYDROGEN.orchestral_color,
            "Piccolo harmonics, flutter-tongue, high register"
        );

        // Registry integration (AC-028-005)
        let registry = build_registry();
        assert_eq!(registry[1].unwrap().atomic_number, 1);
        assert_eq!(registry[1].unwrap().symbol, "H");
        assert!(ElementRegistry::by_symbol("H").is_some());
        assert!(HYDROGEN.validate().is_ok());
    }

    #[test]
    fn test_no_other_dual_mode() {
        for spec in ALL_ELEMENTS.iter().skip(1) {
            assert!(
                !spec.dual_mode,
                "Element {} should not have dual_mode",
                spec.symbol
            );
        }
    }

    #[test]
    fn test_build_registry() {
        let registry = build_registry();
        assert_eq!(registry.len(), 95);
        assert!(registry[0].is_none());
        assert!(registry[1].is_some());
        assert_eq!(registry[1].unwrap().atomic_number, 1);
        assert!(registry[94].is_some());
        assert_eq!(registry[94].unwrap().atomic_number, 94);
    }

    #[test]
    fn test_synthetic_elements() {
        // Tc (43), Pm (61), Po (84), At (85), Rn (86), Fr (87), Ra (88), Ac (89), Th (90), Pa (91), U (92), Np (93), Pu (94)
        let synthetic_numbers = [43, 61, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94];
        for &z in &synthetic_numbers {
            let spec = ALL_ELEMENTS[(z - 1) as usize];
            assert_eq!(
                spec.state_at_stp,
                PhysicalState::Synthetic,
                "Z={} should be Synthetic",
                z
            );
            assert!(spec.is_radioactive, "Z={} should be radioactive", z);
        }
    }

    #[test]
    fn test_liquid_elements() {
        // Hg (80), Br (35)
        let hg = &ALL_ELEMENTS[79]; // Z=80
        assert_eq!(hg.state_at_stp, PhysicalState::Liquid);
        assert_eq!(hg.symbol, "Hg");

        let br = &ALL_ELEMENTS[34]; // Z=35
        assert_eq!(br.state_at_stp, PhysicalState::Liquid);
        assert_eq!(br.symbol, "Br");
    }

    #[test]
    fn test_gas_elements() {
        // H (1), N (7), O (8), F (9), Cl (17), nobles: He (2), Ne (10), Ar (18), Kr (36), Xe (54), Rn (86 - but synthetic)
        let gas_numbers = [1, 7, 8, 9, 17, 2, 10, 18, 36, 54];
        for &z in &gas_numbers {
            let spec = &ALL_ELEMENTS[(z - 1) as usize];
            assert_eq!(
                spec.state_at_stp,
                PhysicalState::Gas,
                "Z={} ({}) should be Gas",
                z,
                spec.symbol
            );
        }
    }

    #[test]
    fn test_noble_gases_are_gas_except_radon() {
        // He, Ne, Ar, Kr, Xe are Gas; Rn is Synthetic
        assert_eq!(HELIUM.state_at_stp, PhysicalState::Gas);
        assert_eq!(NEON.state_at_stp, PhysicalState::Gas);
        assert_eq!(ARGON.state_at_stp, PhysicalState::Gas);
        assert_eq!(KRYPTON.state_at_stp, PhysicalState::Gas);
        assert_eq!(XENON.state_at_stp, PhysicalState::Gas);
        assert_eq!(RADON.state_at_stp, PhysicalState::Synthetic);
    }

    #[test]
    fn test_category_consistency() {
        for spec in ALL_ELEMENTS {
            assert_eq!(spec.block, spec.category.block_char());
        }
    }

    // ============================================================================
    // Validation Tests — Structural Invariants (Task 007)
    // ============================================================================

    /// Test: Exactly 94 elements in the registry
    #[test]
    fn count_94() {
        assert_eq!(ALL_ELEMENTS.len(), 94);
    }

    /// Test: Symbol uniqueness (case-insensitive)
    #[test]
    fn unique_symbols() {
        use std::collections::HashSet;
        let mut seen = HashSet::new();
        for spec in ALL_ELEMENTS {
            let lower = spec.symbol.to_lowercase();
            assert!(
                seen.insert(lower.clone()),
                "Duplicate symbol (case-insensitive): {}",
                spec.symbol
            );
        }
        assert_eq!(seen.len(), 94);
    }

    /// Test: Atomic numbers are sequential 1..=94
    #[test]
    fn atomic_numbers_sequential() {
        for (i, spec) in ALL_ELEMENTS.iter().enumerate() {
            assert_eq!(spec.atomic_number, (i + 1) as u8);
        }
    }

    /// Test: All required fields are populated with valid values
    #[test]
    fn all_fields_populated() {
        for spec in ALL_ELEMENTS {
            // String fields non-empty
            assert!(
                !spec.symbol.is_empty(),
                "Z={}: symbol empty",
                spec.atomic_number
            );
            assert!(
                !spec.name.is_empty(),
                "Z={}: name empty",
                spec.atomic_number
            );
            assert!(
                !spec.sound_description.is_empty(),
                "Z={}: sound_description empty",
                spec.atomic_number
            );
            assert!(
                !spec.signature_fx.is_empty(),
                "Z={}: signature_fx empty",
                spec.atomic_number
            );
            assert!(
                !spec.human_feel.is_empty(),
                "Z={}: human_feel empty",
                spec.atomic_number
            );
            assert!(
                !spec.orchestral_color.is_empty(),
                "Z={}: orchestral_color empty",
                spec.atomic_number
            );

            // Symbol length <= 3
            assert!(
                spec.symbol.len() <= 3,
                "Z={}: symbol too long: {}",
                spec.atomic_number,
                spec.symbol
            );

            // Numeric ranges
            assert!(
                spec.atomic_number >= 1 && spec.atomic_number <= 94,
                "Z={}: atomic_number out of range",
                spec.atomic_number
            );
            assert!(
                spec.group >= 1 && spec.group <= 18,
                "Z={}: group out of range 1-18: {}",
                spec.atomic_number,
                spec.group
            );
            assert!(
                spec.period >= 1 && spec.period <= 7,
                "Z={}: period out of range 1-7: {}",
                spec.atomic_number,
                spec.period
            );
            assert!(
                spec.atomic_mass > 0.0,
                "Z={}: atomic_mass must be > 0",
                spec.atomic_number
            );
            assert!(
                spec.electronegativity >= 0.0,
                "Z={}: electronegativity must be >= 0",
                spec.atomic_number
            );
            assert!(
                spec.ionization_energy > 0.0,
                "Z={}: ionization_energy must be > 0",
                spec.atomic_number
            );
            assert!(
                spec.density >= 0.0,
                "Z={}: density must be >= 0",
                spec.atomic_number
            );
            assert!(
                spec.melting_point >= 0.0,
                "Z={}: melting_point must be >= 0",
                spec.atomic_number
            );
            assert!(
                spec.boiling_point >= 0.0,
                "Z={}: boiling_point must be >= 0",
                spec.atomic_number
            );
            assert!(
                spec.magnetic_moment >= 0.0,
                "Z={}: magnetic_moment must be >= 0",
                spec.atomic_number
            );
            assert!(
                spec.valence <= 8,
                "Z={}: valence unreasonably high: {}",
                spec.atomic_number,
                spec.valence
            );
        }
    }

    /// Test: Block character matches category for all elements
    #[test]
    fn block_category_consistency() {
        for spec in ALL_ELEMENTS {
            assert_eq!(
                spec.block,
                spec.category.block_char(),
                "Z={}: block '{}' != category block '{}'",
                spec.atomic_number,
                spec.block,
                spec.category.block_char()
            );
        }
    }

    /// Test: State at STP correctness for known elements
    #[test]
    fn state_at_stp_correctness() {
        // Liquids at STP: Hg (80), Br (35)
        assert_eq!(
            ALL_ELEMENTS[79].state_at_stp,
            PhysicalState::Liquid,
            "Hg should be Liquid"
        ); // Z=80
        assert_eq!(ALL_ELEMENTS[79].symbol, "Hg");
        assert_eq!(
            ALL_ELEMENTS[34].state_at_stp,
            PhysicalState::Liquid,
            "Br should be Liquid"
        ); // Z=35
        assert_eq!(ALL_ELEMENTS[34].symbol, "Br");

        // Gases at STP: H(1), N(7), O(8), F(9), Cl(17), He(2), Ne(10), Ar(18), Kr(36), Xe(54)
        let gas_numbers = [1, 7, 8, 9, 17, 2, 10, 18, 36, 54];
        for &z in &gas_numbers {
            let spec = &ALL_ELEMENTS[(z - 1) as usize];
            assert_eq!(
                spec.state_at_stp,
                PhysicalState::Gas,
                "Z={} ({}) should be Gas",
                z,
                spec.symbol
            );
        }

        // Synthetics: Tc(43), Pm(61), Po(84), At(85), Rn(86), Fr(87), Ra(88), Ac(89), Th(90), Pa(91), U(92), Np(93), Pu(94)
        let synthetic_numbers = [43, 61, 84, 85, 86, 87, 88, 89, 90, 91, 92, 93, 94];
        for &z in &synthetic_numbers {
            let spec = &ALL_ELEMENTS[(z - 1) as usize];
            assert_eq!(
                spec.state_at_stp,
                PhysicalState::Synthetic,
                "Z={} ({}) should be Synthetic",
                z,
                spec.symbol
            );
            assert!(
                spec.is_radioactive,
                "Z={} ({}) synthetic should be radioactive",
                z, spec.symbol
            );
        }

        // Noble gases (except Rn which is synthetic): He, Ne, Ar, Kr, Xe are Gas
        assert_eq!(HELIUM.state_at_stp, PhysicalState::Gas);
        assert_eq!(NEON.state_at_stp, PhysicalState::Gas);
        assert_eq!(ARGON.state_at_stp, PhysicalState::Gas);
        assert_eq!(KRYPTON.state_at_stp, PhysicalState::Gas);
        assert_eq!(XENON.state_at_stp, PhysicalState::Gas);
        assert_eq!(RADON.state_at_stp, PhysicalState::Synthetic);
    }

    /// Test: Radioactive ↔ half-life consistency
    #[test]
    fn radioactive_half_life_consistency() {
        for spec in ALL_ELEMENTS {
            if spec.is_radioactive {
                assert!(
                    !spec.half_life.is_nan(),
                    "Z={} ({}) is radioactive but has NaN half_life",
                    spec.atomic_number,
                    spec.symbol
                );
                assert!(
                    spec.half_life > 0.0,
                    "Z={} ({}) radioactive but half_life <= 0",
                    spec.atomic_number,
                    spec.symbol
                );
            } else {
                assert!(
                    spec.half_life.is_nan(),
                    "Z={} ({}) not radioactive but has half_life: {}",
                    spec.atomic_number,
                    spec.symbol,
                    spec.half_life
                );
            }
        }
    }

    /// Test: dual_mode only for Hydrogen (Z=1)
    #[test]
    fn dual_mode_only_hydrogen() {
        let mut count = 0;
        for spec in ALL_ELEMENTS {
            if spec.dual_mode {
                count += 1;
                assert_eq!(
                    spec.atomic_number, 1,
                    "Only Hydrogen (Z=1) should have dual_mode=true, got Z={} ({})",
                    spec.atomic_number, spec.symbol
                );
            }
        }
        assert_eq!(count, 1, "Exactly one element should have dual_mode=true");
        let hydrogen_dual_mode = HYDROGEN.dual_mode;
        assert!(hydrogen_dual_mode, "Hydrogen must have dual_mode=true");
    }

    /// Test: All 94 elements have emission_color set (even None)
    #[test]
    fn emission_color_coverage() {
        for spec in ALL_ELEMENTS {
            // Just verify the field exists and is a valid variant - any EmissionColor value is acceptable
            let _ = spec.emission_color;
        }
        // If we get here, all 94 have the field populated
        assert_eq!(ALL_ELEMENTS.len(), 94);
    }

    /// Test: JSON serialization roundtrip (via serde_json::Value to avoid lifetime issues with &'static str)
    #[test]
    fn serialization_roundtrip() {
        use serde_json::{from_str, to_string, Value};

        for spec in ALL_ELEMENTS {
            let json = to_string(spec)
                .unwrap_or_else(|e| panic!("Z={} failed to serialize: {}", spec.atomic_number, e));
            let value: Value = from_str(&json)
                .unwrap_or_else(|e| panic!("Z={} failed to parse JSON: {}", spec.atomic_number, e));

            // Verify key fields roundtrip correctly via Value
            assert_eq!(
                value["atomic_number"].as_u64(),
                Some(spec.atomic_number as u64),
                "Z={} atomic_number mismatch",
                spec.atomic_number
            );
            assert_eq!(
                value["symbol"].as_str(),
                Some(spec.symbol),
                "Z={} symbol mismatch",
                spec.atomic_number
            );
            assert_eq!(
                value["name"].as_str(),
                Some(spec.name),
                "Z={} name mismatch",
                spec.atomic_number
            );
            assert_eq!(
                value["group"].as_u64(),
                Some(spec.group as u64),
                "Z={} group mismatch",
                spec.atomic_number
            );
            assert_eq!(
                value["period"].as_u64(),
                Some(spec.period as u64),
                "Z={} period mismatch",
                spec.atomic_number
            );
            assert_eq!(
                value["block"].as_str(),
                Some(&spec.block.to_string()).map(|s| s.as_str()),
                "Z={} block mismatch",
                spec.atomic_number
            );
            assert_eq!(
                value["dual_mode"].as_bool(),
                Some(spec.dual_mode),
                "Z={} dual_mode mismatch",
                spec.atomic_number
            );
            assert_eq!(
                value["is_radioactive"].as_bool(),
                Some(spec.is_radioactive),
                "Z={} is_radioactive mismatch",
                spec.atomic_number
            );
        }
    }

    /// Test: ElementSpec::validate() passes for all 94 elements
    #[test]
    fn all_validate_ok() {
        for spec in ALL_ELEMENTS {
            spec.validate().unwrap_or_else(|e| {
                panic!(
                    "Z={} ({}) validation failed: {}",
                    spec.atomic_number, spec.symbol, e
                )
            });
        }
    }

    // ============================================================================
    // Cross-Reference Framework Tests (IUPAC Periodic Table)
    // ============================================================================

    /// Test: All groups are valid IUPAC 1–18
    #[test]
    fn group_iupac() {
        for spec in ALL_ELEMENTS {
            assert!(
                spec.group >= 1 && spec.group <= 18,
                "Z={} ({}) group {} out of IUPAC range 1-18",
                spec.atomic_number,
                spec.symbol,
                spec.group
            );
        }
    }

    /// Test: All periods are 1–7
    #[test]
    fn period_correct() {
        for spec in ALL_ELEMENTS {
            assert!(
                spec.period >= 1 && spec.period <= 7,
                "Z={} ({}) period {} out of range 1-7",
                spec.atomic_number,
                spec.symbol,
                spec.period
            );
        }
    }

    /// Test: Block assignment matches electron configuration (s/p/d/f)
    #[test]
    fn block_correct() {
        for spec in ALL_ELEMENTS {
            // Verify block char matches category
            assert_eq!(
                spec.block,
                spec.category.block_char(),
                "Z={} ({}) block '{}' != category '{}'",
                spec.atomic_number,
                spec.symbol,
                spec.block,
                spec.category.block_char()
            );

            // Verify block matches expected from atomic number
            let expected_category = ElementCategory::from_atomic_number(spec.atomic_number);
            assert_eq!(
                spec.category, expected_category,
                "Z={} ({}) category {:?} != expected {:?}",
                spec.atomic_number, spec.symbol, spec.category, expected_category
            );
            assert_eq!(
                spec.block,
                expected_category.block_char(),
                "Z={} ({}) block '{}' != expected '{}'",
                spec.atomic_number,
                spec.symbol,
                spec.block,
                expected_category.block_char()
            );
        }
    }
}
