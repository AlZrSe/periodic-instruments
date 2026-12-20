//! Parameter definitions and management
//!
//! Defines the 6 plugin parameters:
//! 0: Master Gain (0.0–2.0, default 1.0 = 0 dB)
//! 1: Element Selector (1–94, default 1) — EnumParam with 94 labels
//! 2: Mass (0.0–1.0, default 0.5)
//! 3: Reactivity (0.0–1.0, default 0.5)
//! 4: State (0.0–1.0, default 0.5)
//! 5: Radiance (0.0–1.0, default 0.5)

use atomic_float::AtomicF32;
use nice_plug::prelude::*;
use std::sync::Arc;

/// Total number of parameters
pub const PARAMETER_COUNT: usize = 6;

/// Parameter indices
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(usize)]
pub enum ParameterId {
    MasterGain = 0,
    ElementSelector = 1,
    Mass = 2,
    Reactivity = 3,
    State = 4,
    Radiance = 5,
}

impl ParameterId {
    pub fn from_index(index: usize) -> Option<Self> {
        match index {
            0 => Some(ParameterId::MasterGain),
            1 => Some(ParameterId::ElementSelector),
            2 => Some(ParameterId::Mass),
            3 => Some(ParameterId::Reactivity),
            4 => Some(ParameterId::State),
            5 => Some(ParameterId::Radiance),
            _ => None,
        }
    }

    pub fn index(&self) -> usize {
        *self as usize
    }
}

/// Element enum for EnumParam — maps to atomic numbers 1–94
#[derive(Debug, Clone, Copy, PartialEq, Eq, Enum)]
#[repr(u8)]
pub enum Element {
    #[name = "1 H"]
    Hydrogen = 1,
    #[name = "2 He"]
    Helium = 2,
    #[name = "3 Li"]
    Lithium = 3,
    #[name = "4 Be"]
    Beryllium = 4,
    #[name = "5 B"]
    Boron = 5,
    #[name = "6 C"]
    Carbon = 6,
    #[name = "7 N"]
    Nitrogen = 7,
    #[name = "8 O"]
    Oxygen = 8,
    #[name = "9 F"]
    Fluorine = 9,
    #[name = "10 Ne"]
    Neon = 10,
    #[name = "11 Na"]
    Sodium = 11,
    #[name = "12 Mg"]
    Magnesium = 12,
    #[name = "13 Al"]
    Aluminum = 13,
    #[name = "14 Si"]
    Silicon = 14,
    #[name = "15 P"]
    Phosphorus = 15,
    #[name = "16 S"]
    Sulfur = 16,
    #[name = "17 Cl"]
    Chlorine = 17,
    #[name = "18 Ar"]
    Argon = 18,
    #[name = "19 K"]
    Potassium = 19,
    #[name = "20 Ca"]
    Calcium = 20,
    #[name = "21 Sc"]
    Scandium = 21,
    #[name = "22 Ti"]
    Titanium = 22,
    #[name = "23 V"]
    Vanadium = 23,
    #[name = "24 Cr"]
    Chromium = 24,
    #[name = "25 Mn"]
    Manganese = 25,
    #[name = "26 Fe"]
    Iron = 26,
    #[name = "27 Co"]
    Cobalt = 27,
    #[name = "28 Ni"]
    Nickel = 28,
    #[name = "29 Cu"]
    Copper = 29,
    #[name = "30 Zn"]
    Zinc = 30,
    #[name = "31 Ga"]
    Gallium = 31,
    #[name = "32 Ge"]
    Germanium = 32,
    #[name = "33 As"]
    Arsenic = 33,
    #[name = "34 Se"]
    Selenium = 34,
    #[name = "35 Br"]
    Bromine = 35,
    #[name = "36 Kr"]
    Krypton = 36,
    #[name = "37 Rb"]
    Rubidium = 37,
    #[name = "38 Sr"]
    Strontium = 38,
    #[name = "39 Y"]
    Yttrium = 39,
    #[name = "40 Zr"]
    Zirconium = 40,
    #[name = "41 Nb"]
    Niobium = 41,
    #[name = "42 Mo"]
    Molybdenum = 42,
    #[name = "43 Tc"]
    Technetium = 43,
    #[name = "44 Ru"]
    Ruthenium = 44,
    #[name = "45 Rh"]
    Rhodium = 45,
    #[name = "46 Pd"]
    Palladium = 46,
    #[name = "47 Ag"]
    Silver = 47,
    #[name = "48 Cd"]
    Cadmium = 48,
    #[name = "49 In"]
    Indium = 49,
    #[name = "50 Sn"]
    Tin = 50,
    #[name = "51 Sb"]
    Antimony = 51,
    #[name = "52 Te"]
    Tellurium = 52,
    #[name = "53 I"]
    Iodine = 53,
    #[name = "54 Xe"]
    Xenon = 54,
    #[name = "55 Cs"]
    Cesium = 55,
    #[name = "56 Ba"]
    Barium = 56,
    #[name = "57 La"]
    Lanthanum = 57,
    #[name = "58 Ce"]
    Cerium = 58,
    #[name = "59 Pr"]
    Praseodymium = 59,
    #[name = "60 Nd"]
    Neodymium = 60,
    #[name = "61 Pm"]
    Promethium = 61,
    #[name = "62 Sm"]
    Samarium = 62,
    #[name = "63 Eu"]
    Europium = 63,
    #[name = "64 Gd"]
    Gadolinium = 64,
    #[name = "65 Tb"]
    Terbium = 65,
    #[name = "66 Dy"]
    Dysprosium = 66,
    #[name = "67 Ho"]
    Holmium = 67,
    #[name = "68 Er"]
    Erbium = 68,
    #[name = "69 Tm"]
    Thulium = 69,
    #[name = "70 Yb"]
    Ytterbium = 70,
    #[name = "71 Lu"]
    Lutetium = 71,
    #[name = "72 Hf"]
    Hafnium = 72,
    #[name = "73 Ta"]
    Tantalum = 73,
    #[name = "74 W"]
    Tungsten = 74,
    #[name = "75 Re"]
    Rhenium = 75,
    #[name = "76 Os"]
    Osmium = 76,
    #[name = "77 Ir"]
    Iridium = 77,
    #[name = "78 Pt"]
    Platinum = 78,
    #[name = "79 Au"]
    Gold = 79,
    #[name = "80 Hg"]
    Mercury = 80,
    #[name = "81 Tl"]
    Thallium = 81,
    #[name = "82 Pb"]
    Lead = 82,
    #[name = "83 Bi"]
    Bismuth = 83,
    #[name = "84 Po"]
    Polonium = 84,
    #[name = "85 At"]
    Astatine = 85,
    #[name = "86 Rn"]
    Radon = 86,
    #[name = "87 Fr"]
    Francium = 87,
    #[name = "88 Ra"]
    Radium = 88,
    #[name = "89 Ac"]
    Actinium = 89,
    #[name = "90 Th"]
    Thorium = 90,
    #[name = "91 Pa"]
    Protactinium = 91,
    #[name = "92 U"]
    Uranium = 92,
    #[name = "93 Np"]
    Neptunium = 93,
    #[name = "94 Pu"]
    Plutonium = 94,
}

impl Element {
    pub fn from_atomic_number(n: u8) -> Option<Self> {
        if (1..=94).contains(&n) {
            // SAFETY: We've validated the range 1..=94 which matches the Element enum discriminant range
            Some(unsafe { std::mem::transmute::<u8, Element>(n) })
        } else {
            None
        }
    }

    pub fn atomic_number(&self) -> u8 {
        *self as u8
    }
}

/// Plugin parameters struct
#[derive(Params)]
pub struct PeriodicInstrumentsParams {
    #[id = "master_gain"]
    pub master_gain: FloatParam,

    #[id = "element"]
    pub element_selector: EnumParam<Element>,

    #[id = "mass"]
    pub mass: FloatParam,

    #[id = "reactivity"]
    pub reactivity: FloatParam,

    #[id = "state"]
    pub state: FloatParam,

    #[id = "radiance"]
    pub radiance: FloatParam,
}

impl Default for PeriodicInstrumentsParams {
    fn default() -> Self {
        Self {
            master_gain: FloatParam::new(
                "Master Gain",
                1.0,
                FloatRange::Linear { min: 0.0, max: 2.0 },
            )
            .with_unit("dB"),

            element_selector: EnumParam::new("Element Selector", Element::Hydrogen),

            mass: FloatParam::new("Mass", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),

            reactivity: FloatParam::new(
                "Reactivity",
                0.5,
                FloatRange::Linear { min: 0.0, max: 1.0 },
            ),

            state: FloatParam::new("State", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),

            radiance: FloatParam::new("Radiance", 0.5, FloatRange::Linear { min: 0.0, max: 1.0 }),
        }
    }
}

/// Thread-safe parameter storage for audio thread access
#[derive(Debug)]
pub struct ParameterValues {
    pub master_gain: AtomicF32,
    pub element_selector: std::sync::atomic::AtomicU8,
    pub mass: AtomicF32,
    pub reactivity: AtomicF32,
    pub state: AtomicF32,
    pub radiance: AtomicF32,
}

impl Default for ParameterValues {
    fn default() -> Self {
        Self {
            master_gain: AtomicF32::new(1.0),
            element_selector: std::sync::atomic::AtomicU8::new(1),
            mass: AtomicF32::new(0.5),
            reactivity: AtomicF32::new(0.5),
            state: AtomicF32::new(0.5),
            radiance: AtomicF32::new(0.5),
        }
    }
}

impl ParameterValues {
    pub fn new() -> Arc<Self> {
        Arc::new(Self::default())
    }

    /// Get element selector as atomic number (1–94)
    pub fn element_selector(&self) -> u8 {
        self.element_selector
            .load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Set element selector from atomic number (1–94)
    pub fn set_element_selector(&self, value: u8) {
        let clamped = value.clamp(1, 94);
        self.element_selector
            .store(clamped, std::sync::atomic::Ordering::Relaxed);
    }

    /// Get element selector as normalized 0.0–1.0
    pub fn element_selector_normalized(&self) -> f32 {
        (self.element_selector() as f32 - 1.0) / 93.0
    }

    /// Set element selector from normalized 0.0–1.0
    pub fn set_element_selector_normalized(&self, normalized: f32) {
        let value = (normalized * 93.0).round().clamp(0.0, 93.0) as u8 + 1;
        self.set_element_selector(value);
    }

    /// Get macro knob values as array [Mass, Reactivity, State, Radiance]
    pub fn macro_values(&self) -> [f32; 4] {
        [
            self.mass.load(std::sync::atomic::Ordering::Relaxed),
            self.reactivity.load(std::sync::atomic::Ordering::Relaxed),
            self.state.load(std::sync::atomic::Ordering::Relaxed),
            self.radiance.load(std::sync::atomic::Ordering::Relaxed),
        ]
    }

    /// Set parameter by index with validation and clamping
    pub fn set_parameter(&self, index: usize, value: f32) {
        // Handle NaN/Inf
        let value = if value.is_finite() { value } else { f32::NAN };

        match ParameterId::from_index(index) {
            Some(ParameterId::MasterGain) => {
                // Input value is normalized 0.0–1.0, convert to linear 0.0–2.0 for storage
                let linear_gain = if value.is_nan() {
                    1.0 // Default linear gain = 1.0 (0 dB)
                } else {
                    value.clamp(0.0, 1.0) * 2.0
                };
                self.master_gain
                    .store(linear_gain, std::sync::atomic::Ordering::Relaxed);
            }
            Some(ParameterId::ElementSelector) => {
                if value.is_nan() {
                    self.set_element_selector(1);
                } else {
                    let normalized = value.clamp(0.0, 1.0);
                    self.set_element_selector_normalized(normalized);
                }
            }
            Some(ParameterId::Mass) => {
                let clamped = if value.is_nan() {
                    0.5
                } else {
                    value.clamp(0.0, 1.0)
                };
                self.mass
                    .store(clamped, std::sync::atomic::Ordering::Relaxed);
            }
            Some(ParameterId::Reactivity) => {
                let clamped = if value.is_nan() {
                    0.5
                } else {
                    value.clamp(0.0, 1.0)
                };
                self.reactivity
                    .store(clamped, std::sync::atomic::Ordering::Relaxed);
            }
            Some(ParameterId::State) => {
                let clamped = if value.is_nan() {
                    0.5
                } else {
                    value.clamp(0.0, 1.0)
                };
                self.state
                    .store(clamped, std::sync::atomic::Ordering::Relaxed);
            }
            Some(ParameterId::Radiance) => {
                let clamped = if value.is_nan() {
                    0.5
                } else {
                    value.clamp(0.0, 1.0)
                };
                self.radiance
                    .store(clamped, std::sync::atomic::Ordering::Relaxed);
            }
            None => {}
        }
    }

    /// Get parameter by index (normalized 0.0–1.0)
    pub fn get_parameter(&self, index: usize) -> f32 {
        match ParameterId::from_index(index) {
            Some(ParameterId::MasterGain) => {
                let val = self.master_gain.load(std::sync::atomic::Ordering::Relaxed);
                // Normalize 0.0–2.0 to 0.0–1.0
                val * 0.5
            }
            Some(ParameterId::ElementSelector) => self.element_selector_normalized(),
            Some(ParameterId::Mass) => self.mass.load(std::sync::atomic::Ordering::Relaxed),
            Some(ParameterId::Reactivity) => {
                self.reactivity.load(std::sync::atomic::Ordering::Relaxed)
            }
            Some(ParameterId::State) => self.state.load(std::sync::atomic::Ordering::Relaxed),
            Some(ParameterId::Radiance) => self.radiance.load(std::sync::atomic::Ordering::Relaxed),
            None => 0.0,
        }
    }

    /// Get Master Gain as linear gain (0.0–2.0)
    pub fn master_gain_linear(&self) -> f32 {
        self.master_gain.load(std::sync::atomic::Ordering::Relaxed)
    }

    /// Get element selector as atomic number (1–94)
    pub fn element_id(&self) -> u8 {
        self.element_selector()
    }
}

/// Parameter info for tests and host queries
pub fn parameter_info(index: usize) -> Option<ParameterInfoCompat> {
    // In nice-plug, parameters are automatable by default (empty flags = automatable)
    // NON_AUTOMATABLE flag is only set when explicitly disabled
    let flags = ParamFlags::empty();

    match ParameterId::from_index(index) {
        Some(ParameterId::MasterGain) => Some(ParameterInfoCompat {
            name: "Master Gain".to_string(),
            short_name: "Gain".to_string(),
            min_value: 0.0,
            max_value: 2.0,
            default_value: 1.0,
            step_count: None,
            discrete: false,
            unit: Some("dB".to_string()),
            flags,
        }),
        Some(ParameterId::ElementSelector) => Some(ParameterInfoCompat {
            name: "Element Selector".to_string(),
            short_name: "El".to_string(),
            min_value: 1.0,
            max_value: 94.0,
            default_value: 1.0,
            step_count: Some(94),
            discrete: true,
            unit: None,
            flags,
        }),
        Some(ParameterId::Mass) => Some(ParameterInfoCompat {
            name: "Mass".to_string(),
            short_name: "Mass".to_string(),
            min_value: 0.0,
            max_value: 1.0,
            default_value: 0.5,
            step_count: None,
            discrete: false,
            unit: None,
            flags,
        }),
        Some(ParameterId::Reactivity) => Some(ParameterInfoCompat {
            name: "Reactivity".to_string(),
            short_name: "Reac".to_string(),
            min_value: 0.0,
            max_value: 1.0,
            default_value: 0.5,
            step_count: None,
            discrete: false,
            unit: None,
            flags,
        }),
        Some(ParameterId::State) => Some(ParameterInfoCompat {
            name: "State".to_string(),
            short_name: "State".to_string(),
            min_value: 0.0,
            max_value: 1.0,
            default_value: 0.5,
            step_count: None,
            discrete: false,
            unit: None,
            flags,
        }),
        Some(ParameterId::Radiance) => Some(ParameterInfoCompat {
            name: "Radiance".to_string(),
            short_name: "Rad".to_string(),
            min_value: 0.0,
            max_value: 1.0,
            default_value: 0.5,
            step_count: None,
            discrete: false,
            unit: None,
            flags,
        }),
        None => None,
    }
}

/// Compatibility struct for tests and host queries
#[derive(Debug, Clone)]
pub struct ParameterInfoCompat {
    pub name: String,
    pub short_name: String,
    pub min_value: f32,
    pub max_value: f32,
    pub default_value: f32,
    pub step_count: Option<usize>,
    pub discrete: bool,
    pub unit: Option<String>,
    pub flags: ParamFlags,
}

impl ParameterInfoCompat {
    pub fn labels(&self) -> Option<Vec<String>> {
        if self.discrete && self.step_count == Some(94) {
            // Generate element labels for Element Selector
            let mut labels = Vec::with_capacity(94);
            for n in 1..=94 {
                if let Some(el) = Element::from_atomic_number(n) {
                    labels.push(format!("{} {}", n, element_symbol(el)));
                }
            }
            Some(labels)
        } else {
            None
        }
    }
}

/// Get element symbol from Element enum
fn element_symbol(el: Element) -> &'static str {
    match el {
        Element::Hydrogen => "H",
        Element::Helium => "He",
        Element::Lithium => "Li",
        Element::Beryllium => "Be",
        Element::Boron => "B",
        Element::Carbon => "C",
        Element::Nitrogen => "N",
        Element::Oxygen => "O",
        Element::Fluorine => "F",
        Element::Neon => "Ne",
        Element::Sodium => "Na",
        Element::Magnesium => "Mg",
        Element::Aluminum => "Al",
        Element::Silicon => "Si",
        Element::Phosphorus => "P",
        Element::Sulfur => "S",
        Element::Chlorine => "Cl",
        Element::Argon => "Ar",
        Element::Potassium => "K",
        Element::Calcium => "Ca",
        Element::Scandium => "Sc",
        Element::Titanium => "Ti",
        Element::Vanadium => "V",
        Element::Chromium => "Cr",
        Element::Manganese => "Mn",
        Element::Iron => "Fe",
        Element::Cobalt => "Co",
        Element::Nickel => "Ni",
        Element::Copper => "Cu",
        Element::Zinc => "Zn",
        Element::Gallium => "Ga",
        Element::Germanium => "Ge",
        Element::Arsenic => "As",
        Element::Selenium => "Se",
        Element::Bromine => "Br",
        Element::Krypton => "Kr",
        Element::Rubidium => "Rb",
        Element::Strontium => "Sr",
        Element::Yttrium => "Y",
        Element::Zirconium => "Zr",
        Element::Niobium => "Nb",
        Element::Molybdenum => "Mo",
        Element::Technetium => "Tc",
        Element::Ruthenium => "Ru",
        Element::Rhodium => "Rh",
        Element::Palladium => "Pd",
        Element::Silver => "Ag",
        Element::Cadmium => "Cd",
        Element::Indium => "In",
        Element::Tin => "Sn",
        Element::Antimony => "Sb",
        Element::Tellurium => "Te",
        Element::Iodine => "I",
        Element::Xenon => "Xe",
        Element::Cesium => "Cs",
        Element::Barium => "Ba",
        Element::Lanthanum => "La",
        Element::Cerium => "Ce",
        Element::Praseodymium => "Pr",
        Element::Neodymium => "Nd",
        Element::Promethium => "Pm",
        Element::Samarium => "Sm",
        Element::Europium => "Eu",
        Element::Gadolinium => "Gd",
        Element::Terbium => "Tb",
        Element::Dysprosium => "Dy",
        Element::Holmium => "Ho",
        Element::Erbium => "Er",
        Element::Thulium => "Tm",
        Element::Ytterbium => "Yb",
        Element::Lutetium => "Lu",
        Element::Hafnium => "Hf",
        Element::Tantalum => "Ta",
        Element::Tungsten => "W",
        Element::Rhenium => "Re",
        Element::Osmium => "Os",
        Element::Iridium => "Ir",
        Element::Platinum => "Pt",
        Element::Gold => "Au",
        Element::Mercury => "Hg",
        Element::Thallium => "Tl",
        Element::Lead => "Pb",
        Element::Bismuth => "Bi",
        Element::Polonium => "Po",
        Element::Astatine => "At",
        Element::Radon => "Rn",
        Element::Francium => "Fr",
        Element::Radium => "Ra",
        Element::Actinium => "Ac",
        Element::Thorium => "Th",
        Element::Protactinium => "Pa",
        Element::Uranium => "U",
        Element::Neptunium => "Np",
        Element::Plutonium => "Pu",
    }
}

// ============================================================================
// MIDI Learn System
// ============================================================================

/// MIDI CC to parameter binding
#[derive(Debug, Clone, Copy, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub struct MidiCCBinding {
    /// MIDI channel (0-15)
    pub channel: u8,
    /// MIDI controller number (0-127)
    pub controller: u8,
    /// Target parameter index (0-5)
    pub param_index: usize,
}

impl MidiCCBinding {
    /// Create a new binding with validation
    pub fn new(channel: u8, controller: u8, param_index: usize) -> Option<Self> {
        if channel <= 15 && controller <= 127 && param_index < PARAMETER_COUNT {
            Some(Self {
                channel,
                controller,
                param_index,
            })
        } else {
            None
        }
    }

    /// Get the lookup key for this binding (channel * 128 + controller)
    pub fn lookup_key(&self) -> usize {
        (self.channel as usize) * 128 + (self.controller as usize)
    }

    /// Human-readable description
    pub fn description(&self) -> String {
        let param_name = match self.param_index {
            0 => "Master Gain",
            1 => "Element Selector",
            2 => "Mass",
            3 => "Reactivity",
            4 => "State",
            5 => "Radiance",
            _ => "Unknown",
        };
        format!(
            "Ch {} CC {} → {}",
            self.channel + 1,
            self.controller,
            param_name
        )
    }
}

/// MIDI Learn bindings storage — fixed array for O(1) lookup
/// Index = channel * 128 + controller (0..2047)
#[derive(Debug, Clone, serde::Serialize, serde::Deserialize)]
pub struct MidiLearnBindings {
    /// For each (channel, controller), stores the target parameter index + 1 (0 = no binding)
    #[serde(with = "serde_arrays")]
    bindings: [u8; 2048], // 16 channels * 128 controllers
}

impl Default for MidiLearnBindings {
    fn default() -> Self {
        Self {
            bindings: [0; 2048],
        }
    }
}

// Serde helper for fixed-size arrays
mod serde_arrays {
    use serde::{Deserialize, Deserializer, Serializer};

    pub fn serialize<S>(arr: &[u8; 2048], serializer: S) -> Result<S::Ok, S::Error>
    where
        S: Serializer,
    {
        serializer.collect_seq(arr.iter())
    }

    pub fn deserialize<'de, D>(deserializer: D) -> Result<[u8; 2048], D::Error>
    where
        D: Deserializer<'de>,
    {
        let vec = Vec::<u8>::deserialize(deserializer)?;
        if vec.len() != 2048 {
            return Err(serde::de::Error::custom("Expected array of length 2048"));
        }
        let mut arr = [0u8; 2048];
        arr.copy_from_slice(&vec);
        Ok(arr)
    }
}

impl MidiLearnBindings {
    /// Maximum number of possible bindings
    pub const MAX_BINDINGS: usize = 2048;

    /// Create new empty bindings
    pub fn new() -> Self {
        Self::default()
    }

    /// Add or update a binding
    /// Returns the previous binding if one existed
    pub fn set_binding(&mut self, binding: MidiCCBinding) -> Option<MidiCCBinding> {
        let key = binding.lookup_key();
        let prev_param = self.bindings[key];
        self.bindings[key] = binding.param_index as u8 + 1; // +1 so 0 = empty
        if prev_param > 0 {
            Some(MidiCCBinding {
                channel: binding.channel,
                controller: binding.controller,
                param_index: (prev_param - 1) as usize,
            })
        } else {
            None
        }
    }

    /// Get binding for a specific channel and controller
    pub fn get_binding(&self, channel: u8, controller: u8) -> Option<MidiCCBinding> {
        if channel > 15 || controller > 127 {
            return None;
        }
        let key = (channel as usize) * 128 + (controller as usize);
        let param_plus_one = self.bindings[key];
        if param_plus_one > 0 {
            Some(MidiCCBinding {
                channel,
                controller,
                param_index: (param_plus_one - 1) as usize,
            })
        } else {
            None
        }
    }

    /// Remove binding for a specific channel and controller
    pub fn remove_binding(&mut self, channel: u8, controller: u8) -> Option<MidiCCBinding> {
        if channel > 15 || controller > 127 {
            return None;
        }
        let key = (channel as usize) * 128 + (controller as usize);
        let param_plus_one = self.bindings[key];
        if param_plus_one > 0 {
            self.bindings[key] = 0;
            Some(MidiCCBinding {
                channel,
                controller,
                param_index: (param_plus_one - 1) as usize,
            })
        } else {
            None
        }
    }

    /// Remove all bindings targeting a specific parameter
    pub fn clear_parameter(&mut self, param_index: usize) -> Vec<MidiCCBinding> {
        let mut removed = Vec::new();
        if param_index >= PARAMETER_COUNT {
            return removed;
        }
        let target = param_index as u8 + 1;
        for (key, binding) in self
            .bindings
            .iter_mut()
            .enumerate()
            .take(Self::MAX_BINDINGS)
        {
            if *binding == target {
                let channel = (key / 128) as u8;
                let controller = (key % 128) as u8;
                *binding = 0;
                removed.push(MidiCCBinding {
                    channel,
                    controller,
                    param_index,
                });
            }
        }
        removed
    }

    /// Clear all bindings
    pub fn clear_all(&mut self) -> Vec<MidiCCBinding> {
        let mut removed = Vec::with_capacity(Self::MAX_BINDINGS);
        for (key, binding) in self
            .bindings
            .iter_mut()
            .enumerate()
            .take(Self::MAX_BINDINGS)
        {
            let param_plus_one = *binding;
            if param_plus_one > 0 {
                let channel = (key / 128) as u8;
                let controller = (key % 128) as u8;
                *binding = 0;
                removed.push(MidiCCBinding {
                    channel,
                    controller,
                    param_index: (param_plus_one - 1) as usize,
                });
            }
        }
        removed
    }

    /// Get all active bindings
    pub fn all_bindings(&self) -> Vec<MidiCCBinding> {
        self.bindings
            .iter()
            .enumerate()
            .take(Self::MAX_BINDINGS)
            .filter_map(|(key, &param_plus_one)| {
                if param_plus_one > 0 {
                    let channel = (key / 128) as u8;
                    let controller = (key % 128) as u8;
                    Some(MidiCCBinding {
                        channel,
                        controller,
                        param_index: (param_plus_one - 1) as usize,
                    })
                } else {
                    None
                }
            })
            .collect()
    }

    /// Count of active bindings
    pub fn count(&self) -> usize {
        self.bindings.iter().filter(|&&b| b > 0).count()
    }

    /// Check if a specific CC is bound to any parameter
    pub fn is_bound(&self, channel: u8, controller: u8) -> bool {
        self.get_binding(channel, controller).is_some()
    }
}

/// MIDI Learn mode state per parameter
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MidiLearnState {
    /// Which parameter (if any) is currently in learn mode
    /// None = no learn active, Some(index) = parameter index in learn mode
    pub learn_target: Option<usize>,
}

impl MidiLearnState {
    /// Activate learn mode for a parameter
    /// Returns true if learn mode was activated (was not already active for another param)
    pub fn activate_learn(&mut self, param_index: usize) -> bool {
        if param_index >= PARAMETER_COUNT {
            return false;
        }
        // Deactivate any existing learn mode
        self.learn_target = Some(param_index);
        true
    }

    /// Deactivate learn mode for a parameter (cancel)
    pub fn deactivate_learn(&mut self, param_index: usize) -> bool {
        if self.learn_target == Some(param_index) {
            self.learn_target = None;
            true
        } else {
            false
        }
    }

    /// Check if a parameter is in learn mode
    pub fn is_learning(&self, param_index: usize) -> bool {
        self.learn_target == Some(param_index)
    }

    /// Get the currently learning parameter index
    pub fn learning_param(&self) -> Option<usize> {
        self.learn_target
    }

    /// Capture a CC for the currently learning parameter
    /// Returns the created binding if successful
    pub fn capture_cc(
        &mut self,
        channel: u8,
        controller: u8,
        bindings: &mut MidiLearnBindings,
    ) -> Option<MidiCCBinding> {
        if let Some(param_index) = self.learn_target {
            if channel <= 15 && controller <= 127 {
                let binding = MidiCCBinding::new(channel, controller, param_index)?;
                bindings.set_binding(binding);
                self.learn_target = None; // Auto-exit learn mode
                return Some(binding);
            }
        }
        None
    }
}

/// Scale MIDI CC value (0-127) to parameter normalized range (0.0-1.0)
pub fn scale_cc_to_normalized(cc_value: u8) -> f32 {
    (cc_value as f32) / 127.0
}

/// Scale normalized value (0.0-1.0) to parameter's native range
pub fn scale_normalized_to_param(param_index: usize, normalized: f32) -> f32 {
    match ParameterId::from_index(param_index) {
        Some(ParameterId::MasterGain) => {
            // Master Gain: 0.0-1.0 normalized → 0.0-2.0 linear
            normalized * 2.0
        }
        Some(ParameterId::ElementSelector) => {
            // Element Selector: 0.0-1.0 → discrete 1-94 (handled by quantize)
            normalized
        }
        Some(ParameterId::Mass)
        | Some(ParameterId::Reactivity)
        | Some(ParameterId::State)
        | Some(ParameterId::Radiance) => {
            // Macros: 0.0-1.0 normalized → 0.0-1.0 native
            normalized
        }
        None => normalized,
    }
}

/// Quantize normalized value to Element Selector discrete steps (1-94)
pub fn quantize_element_selector(normalized: f32) -> u8 {
    let clamped = normalized.clamp(0.0, 1.0);
    let step = (clamped * 93.0).round() as u8; // 0-93
    (step + 1).clamp(1, 94) // 1-94
}

#[cfg(test)]
mod midi_learn_tests {
    use super::*;

    #[test]
    fn test_midi_cc_binding_creation() {
        let binding = MidiCCBinding::new(0, 1, 0).unwrap();
        assert_eq!(binding.channel, 0);
        assert_eq!(binding.controller, 1);
        assert_eq!(binding.param_index, 0);
        assert_eq!(binding.lookup_key(), 1);

        // Invalid channel
        assert!(MidiCCBinding::new(16, 1, 0).is_none());
        // Invalid controller
        assert!(MidiCCBinding::new(0, 128, 0).is_none());
        // Invalid param_index
        assert!(MidiCCBinding::new(0, 1, 6).is_none());
    }

    #[test]
    fn test_midi_learn_bindings_set_get() {
        let mut bindings = MidiLearnBindings::new();
        let b1 = MidiCCBinding::new(0, 1, 0).unwrap();
        let b2 = MidiCCBinding::new(0, 74, 2).unwrap();

        // Set first binding
        assert!(bindings.set_binding(b1).is_none());
        assert_eq!(bindings.get_binding(0, 1), Some(b1));

        // Set second binding
        assert!(bindings.set_binding(b2).is_none());
        assert_eq!(bindings.get_binding(0, 74), Some(b2));

        // Overwrite first binding
        let b3 = MidiCCBinding::new(0, 1, 3).unwrap();
        let prev = bindings.set_binding(b3);
        assert_eq!(prev, Some(b1));
        assert_eq!(bindings.get_binding(0, 1), Some(b3));
    }

    #[test]
    fn test_midi_learn_bindings_remove() {
        let mut bindings = MidiLearnBindings::new();
        let b1 = MidiCCBinding::new(1, 10, 4).unwrap();
        bindings.set_binding(b1);

        // Remove existing
        let removed = bindings.remove_binding(1, 10);
        assert_eq!(removed, Some(b1));
        assert_eq!(bindings.get_binding(1, 10), None);

        // Remove non-existing
        assert!(bindings.remove_binding(1, 10).is_none());
    }

    #[test]
    fn test_midi_learn_bindings_clear_parameter() {
        let mut bindings = MidiLearnBindings::new();
        bindings.set_binding(MidiCCBinding::new(0, 1, 0).unwrap());
        bindings.set_binding(MidiCCBinding::new(0, 74, 0).unwrap());
        bindings.set_binding(MidiCCBinding::new(1, 11, 2).unwrap());

        // Clear parameter 0 (Master Gain)
        let removed = bindings.clear_parameter(0);
        assert_eq!(removed.len(), 2);
        assert!(bindings.get_binding(0, 1).is_none());
        assert!(bindings.get_binding(0, 74).is_none());
        // Parameter 2 binding should remain
        assert_eq!(
            bindings.get_binding(1, 11),
            Some(MidiCCBinding::new(1, 11, 2).unwrap())
        );
    }

    #[test]
    fn test_midi_learn_bindings_clear_all() {
        let mut bindings = MidiLearnBindings::new();
        bindings.set_binding(MidiCCBinding::new(0, 1, 0).unwrap());
        bindings.set_binding(MidiCCBinding::new(1, 74, 2).unwrap());

        let removed = bindings.clear_all();
        assert_eq!(removed.len(), 2);
        assert_eq!(bindings.count(), 0);
        assert!(bindings.all_bindings().is_empty());
    }

    #[test]
    fn test_midi_learn_state() {
        let mut state = MidiLearnState::default();
        let mut bindings = MidiLearnBindings::new();

        // Activate learn for param 0
        assert!(state.activate_learn(0));
        assert!(state.is_learning(0));
        assert!(!state.is_learning(1));

        // Activate learn for param 2 (should deactivate param 0)
        assert!(state.activate_learn(2));
        assert!(!state.is_learning(0));
        assert!(state.is_learning(2));

        // Capture CC
        let binding = state.capture_cc(0, 74, &mut bindings);
        assert_eq!(binding, Some(MidiCCBinding::new(0, 74, 2).unwrap()));
        assert!(!state.is_learning(2)); // Auto-exited
        assert_eq!(
            bindings.get_binding(0, 74),
            Some(MidiCCBinding::new(0, 74, 2).unwrap())
        );

        // Cancel learn
        state.activate_learn(1);
        assert!(state.deactivate_learn(1));
        assert!(!state.is_learning(1));
    }

    #[test]
    fn test_scale_cc_to_normalized() {
        assert!((scale_cc_to_normalized(0) - 0.0).abs() < f32::EPSILON);
        assert!((scale_cc_to_normalized(63) - 63.0 / 127.0).abs() < 0.001);
        assert!((scale_cc_to_normalized(127) - 1.0).abs() < f32::EPSILON);
    }

    #[test]
    fn test_scale_normalized_to_param() {
        // Master Gain: 0.0-1.0 → 0.0-2.0
        assert!((scale_normalized_to_param(0, 0.0) - 0.0).abs() < f32::EPSILON);
        assert!((scale_normalized_to_param(0, 0.5) - 1.0).abs() < f32::EPSILON);
        assert!((scale_normalized_to_param(0, 1.0) - 2.0).abs() < f32::EPSILON);

        // Macros: 0.0-1.0 → 0.0-1.0
        for i in 2..6 {
            assert!((scale_normalized_to_param(i, 0.0) - 0.0).abs() < f32::EPSILON);
            assert!((scale_normalized_to_param(i, 0.5) - 0.5).abs() < f32::EPSILON);
            assert!((scale_normalized_to_param(i, 1.0) - 1.0).abs() < f32::EPSILON);
        }
    }

    #[test]
    fn test_quantize_element_selector() {
        assert_eq!(quantize_element_selector(0.0), 1); // H
        assert_eq!(quantize_element_selector(1.0 / 93.0), 2); // He
        assert_eq!(quantize_element_selector(0.5), 48); // Cd (approx middle)
        assert_eq!(quantize_element_selector(1.0), 94); // Pu
                                                        // Clamping
        assert_eq!(quantize_element_selector(-0.1), 1);
        assert_eq!(quantize_element_selector(1.1), 94);
    }
}

// ============================================================================
// VST3 Program List Support
// ============================================================================

use crate::elements::factory::ElementCategory as GroupCategory;
use crate::elements::registry::ElementRegistry;
use crate::presets::model::{PresetIndex, PresetMetadata};

/// VST3 Program List for Periodic Instruments
///
/// Maps VST3 program numbers (1-based) to presets:
/// - Programs 1–94: Factory presets (Hydrogen through Plutonium)
/// - Programs 95+: User presets (in alphabetical order by name)
#[derive(Debug, Clone, Default)]
pub struct ProgramList {
    /// Program names for host display (1-based index = program number - 1)
    program_names: Vec<String>,
    /// Mapping from program index (0-based) to (file_name, is_factory)
    program_map: Vec<(String, bool)>,
}

impl ProgramList {
    /// Create a new program list from the preset index
    pub fn from_index(index: &PresetIndex) -> Self {
        let mut program_names = Vec::new();
        let mut program_map = Vec::new();

        // Factory presets 1–94 (programs 1–94)
        for z in 1..=94 {
            if let Some(spec) = ElementRegistry::get(z) {
                let name = format!("{} Default", spec.name);
                program_names.push(name);
                program_map.push((format!("factory_{:03}.json", z), true));
            }
        }

        // User presets (programs 95+)
        let mut user_entries = index.filter_by_factory(false);
        // Sort user presets by name for stable ordering
        user_entries.sort_by(|a, b| a.metadata.name.cmp(&b.metadata.name));

        for entry in user_entries {
            program_names.push(entry.metadata.name.clone());
            program_map.push((entry.file_name.clone(), false));
        }

        Self {
            program_names,
            program_map,
        }
    }

    /// Create an empty program list (factory presets only)
    pub fn factory_only() -> Self {
        let index = crate::presets::factory::build_factory_index();
        Self::from_index(&index)
    }

    /// Get total number of programs
    pub fn count(&self) -> usize {
        self.program_names.len()
    }

    /// Get program name by 1-based program number (VST3 convention)
    /// Returns None if program number is out of range
    pub fn get_name(&self, program_number: usize) -> Option<&str> {
        // VST3 uses 1-based program numbers
        if program_number == 0 || program_number > self.program_names.len() {
            return None;
        }
        Some(&self.program_names[program_number - 1])
    }

    /// Get program info by 1-based program number
    /// Returns (display_name, file_name, is_factory)
    pub fn get_program_info(&self, program_number: usize) -> Option<(&str, &str, bool)> {
        if program_number == 0 || program_number > self.program_map.len() {
            return None;
        }
        let (file_name, is_factory) = &self.program_map[program_number - 1];
        let name = &self.program_names[program_number - 1];
        Some((name, file_name, *is_factory))
    }

    /// Get current program number (1-based) for a given file name and factory flag
    pub fn find_program_number(&self, file_name: &str, is_factory: bool) -> Option<usize> {
        self.program_map
            .iter()
            .position(|(fn_, if_)| fn_ == file_name && *if_ == is_factory)
            .map(|i| i + 1) // 1-based
    }

    /// Refresh from index (call when presets change)
    pub fn refresh(&mut self, index: &PresetIndex) {
        *self = Self::from_index(index);
    }

    /// Get the factory preset count (always 94)
    pub fn factory_count(&self) -> usize {
        94
    }

    /// Check if a program number corresponds to a factory preset
    pub fn is_factory_program(&self, program_number: usize) -> bool {
        program_number > 0 && program_number <= 94 && program_number <= self.program_map.len()
    }

    /// Get all program names as a slice (for host enumeration)
    pub fn all_names(&self) -> &[String] {
        &self.program_names
    }
}

/// Program change event for lock-free queue
#[derive(Debug, Clone, Copy)]
pub struct ProgramChangeEvent {
    /// 1-based program number (VST3 convention)
    pub program_number: usize,
}

impl ProgramChangeEvent {
    pub fn new(program_number: usize) -> Self {
        Self { program_number }
    }
}

#[cfg(test)]
mod program_list_tests {
    use super::*;
    use crate::presets::factory;

    #[test]
    fn test_program_list_factory_presets() {
        let index = factory::build_factory_index();
        let program_list = ProgramList::from_index(&index);

        // Should have 94 factory programs
        assert_eq!(program_list.count(), 94);
        assert_eq!(program_list.factory_count(), 94);

        // Check first program (Hydrogen)
        let name = program_list.get_name(1).unwrap();
        assert_eq!(name, "Hydrogen Default");

        // Check last factory program (Plutonium)
        let name = program_list.get_name(94).unwrap();
        assert_eq!(name, "Plutonium Default");

        // Program 95 doesn't exist (no user presets)
        assert!(program_list.get_name(95).is_none());
    }

    #[test]
    fn test_program_list_with_user_presets() {
        let mut index = factory::build_factory_index();

        // Add a mock user preset entry
        let spec = ElementRegistry::get(26).unwrap();
        let entry = crate::presets::model::PresetIndexEntry {
            file_name: "my_preset.json".to_string(),
            metadata: PresetMetadata::from_patch(
                &factory::get_factory_preset(26).unwrap().patch,
                &spec,
                false,
            ),
            schema_version: 1,
        };
        index.upsert(entry);

        let program_list = ProgramList::from_index(&index);

        // Should have 95 programs (94 factory + 1 user)
        assert_eq!(program_list.count(), 95);

        // Program 95 should be the user preset
        let name = program_list.get_name(95).unwrap();
        assert_eq!(name, "Iron Default"); // From factory preset name

        let info = program_list.get_program_info(95).unwrap();
        assert_eq!(info.0, "Iron Default");
        assert_eq!(info.1, "my_preset.json");
        assert!(!info.2); // Not factory
    }

    #[test]
    fn test_program_list_find_program_number() {
        let index = factory::build_factory_index();
        let program_list = ProgramList::from_index(&index);

        // Find factory preset
        let prog = program_list.find_program_number("factory_026.json", true);
        assert_eq!(prog, Some(26)); // Iron is atomic number 26

        let prog = program_list.find_program_number("factory_001.json", true);
        assert_eq!(prog, Some(1)); // Hydrogen

        let prog = program_list.find_program_number("factory_094.json", true);
        assert_eq!(prog, Some(94)); // Plutonium

        // Not found
        assert!(program_list
            .find_program_number("nonexistent.json", true)
            .is_none());
        assert!(program_list
            .find_program_number("factory_026.json", false)
            .is_none());
    }

    #[test]
    fn test_program_list_factory_only() {
        let program_list = ProgramList::factory_only();
        assert_eq!(program_list.count(), 94);
        assert_eq!(program_list.get_name(1), Some("Hydrogen Default"));
        assert_eq!(program_list.get_name(94), Some("Plutonium Default"));
    }

    #[test]
    fn test_program_list_is_factory_program() {
        let index = factory::build_factory_index();
        let program_list = ProgramList::from_index(&index);

        assert!(program_list.is_factory_program(1));
        assert!(program_list.is_factory_program(50));
        assert!(program_list.is_factory_program(94));
        assert!(!program_list.is_factory_program(0));
        assert!(!program_list.is_factory_program(95));
        assert!(!program_list.is_factory_program(100));
    }

    #[test]
    fn test_program_list_all_names() {
        let index = factory::build_factory_index();
        let program_list = ProgramList::from_index(&index);

        let names = program_list.all_names();
        assert_eq!(names.len(), 94);
        assert_eq!(names[0], "Hydrogen Default");
        assert_eq!(names[93], "Plutonium Default");
    }
}
