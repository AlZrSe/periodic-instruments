//
// Element Detail View Implementation
//

#include "element_detail_view.h"
#include "periodic_table_view.h"
#include <cstdio>

namespace PeriodicInstruments {

// Element detail data (matching docs/elements.md)
static const ElementDetailData elementDetails[95] = {
    {"", "", "", "", "", "", ""}, // 0
    {"Hydrogen", "H", "The primordial element. Clean, fundamental sine-wave purity with subtle harmonic generation.", "Spectral Gate", "Pristine, transparent, elemental", "Pure sine fundamental", "Mass→Oscillator purity; Reactivity→Harmonic excitation; State→Wavefold depth; Radiance→Spectral tilt"},
    {"Helium", "He", "Noble gas. Ultra-stable, glassy textures with metallic shimmer.", "Resonant Comb Filter", "Ethereal, suspended, weightless", "Glassy high-end shimmer", "Mass→Comb delay; Reactivity→Feedback; State→Damping; Radiance→High-pass"},
    {"Lithium", "Li", "Alkali metal. Soft, reactive, warm analog-style bass with gentle saturation.", "Tube Saturation", "Warm, pliable, responsive", "Warm amber glow", "Mass→Oscillator weight; Reactivity→Saturation drive; State→Filter resonance; Radiance→Brightness"},
    {"Beryllium", "Be", "Alkaline earth. Hard, transparent, crystalline FM tones.", "Phase Modulation", "Precise, crystalline, articulate", "Crystalline transparency", "Mass→Operator ratio; Reactivity→Mod index; State→Feedback; Radiance→Spectral centroid"},
    {"Boron", "B", "Metalloid. Complex, multiphonic textures with strange attractors.", "Wavefolder", "Complex, multifaceted, unpredictable", "Iridescent multiplicity", "Mass→Fold threshold; Reactivity→Fold symmetry; State→Asymmetry; Radiance→Harmonic spread"},
    {"Carbon", "C", "Nonmetal. The basis of organic synthesis. Versatile, evolving, life-like.", "Formant Filter", "Organic, breathing, evolving", "Living organic warmth", "Mass→Formant frequency; Reactivity→Formant shift; State→Q factor; Radiance→Spectral envelope"},
    {"Nitrogen", "N", "Nonmetal. Atmospheric, airy pads with subtle granular motion.", "Granular Cloud", "Airy, diffuse, atmospheric", "Atmospheric haze", "Mass→Grain size; Reactivity→Density; State→Randomness; Radiance→High-frequency content"},
    {"Oxygen", "O", "Nonmetal. Oxidizing, bright, supportive sustain with vocal formants.", "Vocal Formant", "Breathing, sustaining, vital", "Life-supporting clarity", "Mass→Formant base; Reactivity→Vowel morph; State→Breath noise; Radiance→Brilliance"},
    {"Fluorine", "F", "Halogen. Most reactive. Aggressive, biting distortion with high resonance.", "Hard Clipper", "Aggressive, corrosive, intense", "Violent reactivity", "Mass→Clip threshold; Reactivity→Asymmetry; State→Feedback; Radiance→Harshness"},
    {"Neon", "Ne", "Noble gas. Glowing, sign-wave purity with subtle ring modulation.", "Ring Modulator", "Glowing, ethereal, sign-like", "Neon sign glow", "Mass→Carrier freq; Reactivity→Mod freq; State→Mix; Radiance→Sideband spread"},
    {"Sodium", "Na", "Alkali metal. Salty, warm, reactive bass with explosive transients.", "Transient Shaper", "Salty, explosive, reactive", "Yellow flame warmth", "Mass→Body; Reactivity→Attack; State→Sustain; Radiance→Click"},
    {"Magnesium", "Mg", "Alkaline earth. Light, bright, burning with intense white light.", "Spectral Brightener", "Bright, intense, flaring", "Blinding white light", "Mass→Fundamental; Reactivity→Harmonic series; State→Brightness; Radiance→Spectral tilt"},
    {"Aluminium", "Al", "Post-transition. Lightweight, reflective, versatile metallic timbres.", "Metallic Resonator", "Light, reflective, versatile", "Silver metallic sheen", "Mass→Resonator size; Reactivity→Damping; State→Material; Radiance→Reflectivity"},
    {"Silicon", "Si", "Metalloid. Semiconductor. Precise, digital-style waveforms with quantization.", "Bit Crusher", "Precise, digital, structured", "Semiconductor logic", "Mass→Bit depth; Reactivity→Sample rate; State→Quantization; Radiance→Aliasing"},
    {"Phosphorus", "P", "Nonmetal. Glowing, phosphorescent textures with slow evolution.", "Phaser", "Glowing, slow, evolving", "Phosphorescent glow", "Mass→Phase stages; Reactivity→Rate; State→Depth; Radiance→Feedback"},
    {"Sulfur", "S", "Nonmetal. Volcanic, raw, distorted with complex harmonic stacks.", "Distortion", "Raw, volcanic, complex", "Volcanic yellow", "Mass→Drive; Reactivity→Tone; State→Mix; Radiance→Post-filter"},
    {"Chlorine", "Cl", "Halogen. Toxic, piercing, chlorinated resonance with comb filtering.", "Comb Filter", "Piercing, toxic, resonant", "Pale green toxicity", "Mass→Delay; Reactivity→Feedback; State→Damping; Radiance→High-pass"},
    {"Argon", "Ar", "Noble gas. Dense, inert, heavy atmospheric drones.", "Reverb", "Dense, inert, enveloping", "Heavy atmospheric blanket", "Mass→Room size; Reactivity→Decay; State→Diffusion; Radiance→Damping"},
    {"Potassium", "K", "Alkali metal. Highly reactive, explosive low-end with radioactive decay.", "Decay Envelope", "Explosive, radioactive, decaying", "Violet flame", "Mass→Decay time; Reactivity→Curve; State→Hold; Radiance→Retrigger"},
    {"Calcium", "Ca", "Alkaline earth. Structural, bone-like harmonic stacks with crystalline clarity.", "Harmonic Stacker", "Structural, crystalline, stacked", "Bone white structure", "Mass→Stack count; Reactivity→Detune; State→Spread; Radiance→Brightness"},
    {"Scandium", "Sc", "Transition metal. Rare, light, aerospace-grade metallic resonance.", "Physical Model", "Rare, light, aerospace", "Aerospace titanium", "Mass→Mass; Reactivity→Stiffness; State→Damping; Radiance→Excitation"},
    {"Titanium", "Ti", "Transition metal. Strong, lightweight, biocompatible resonant bodies.", "Modal Synth", "Strong, light, biocompatible", "Titanium strength", "Mass→Mode density; Reactivity→Damping; State→Excitation; Radiance→Brightness"},
    {"Vanadium", "V", "Transition metal. Colorful oxidation states, multi-timbral morphing.", "Morphing Osc", "Colorful, multi-state, morphing", "Oxidation rainbow", "Mass→Morph position; Reactivity→Morph rate; State→States; Radiance→Interpolation"},
    {"Chromium", "Cr", "Transition metal. Hard, shiny, high-polish reflective surfaces.", "Spectral Polisher", "Hard, shiny, reflective", "Mirror chrome", "Mass→Polish; Reactivity→Reflection; State→Roughness; Radiance→Specular"},
    {"Manganese", "Mn", "Transition metal. Essential, enzymatic, complex multi-envelope shaping.", "Multi Envelope", "Essential, enzymatic, complex", "Enzymatic complexity", "Mass→Stages; Reactivity→Curve; State→Loop; Radiance→Modulation"},
    {"Iron", "Fe", "Transition metal. The core. Heavy, magnetic, fundamental industrial weight.", "Ferrous Resonator", "Heavy, magnetic, fundamental", "Industrial iron core", "Mass→Mass; Reactivity→Magnetism; State→Hysteresis; Radiance→Rust"},
    {"Cobalt", "Co", "Transition metal. Blue pigment, deep resonant cobalt glass tones.", "Blue Resonator", "Deep, pigmented, resonant", "Cobalt blue depth", "Mass→Depth; Reactivity→Color; State→Transparency; Radiance→Luminescence"},
    {"Nickel", "Ni", "Transition metal. Ferromagnetic, alloying, versatile metallic character.", "Alloy Oscillator", "Ferromagnetic, alloying", "Nickel alloy", "Mass→Alloy ratio; Reactivity→Magnetism; State→Hardness; Radiance→Polish"},
    {"Copper", "Cu", "Transition metal. Conductive, warm, reddish-orange conductive timbres.", "Conductive Delay", "Conductive, warm, flowing", "Copper conductivity", "Mass→Conductivity; Reactivity→Resistance; State→Inductance; Radiance→Skin effect"},
    {"Zinc", "Zn", "Transition metal. Galvanized, protective, sacrificial corrosion textures.", "Corrosion Sim", "Galvanized, protective", "Galvanized gray", "Mass→Protection; Reactivity→Sacrifice; State→Patina; Radiance→Oxidation"},
    {"Gallium", "Ga", "Post-transition. Low melting point, liquid metal morphing textures.", "Morphing Filter", "Liquid, morphing, low-melt", "Liquid metal", "Mass→Melt point; Reactivity→Flow; State→Surface tension; Radiance→Reflectivity"},
    {"Germanium", "Ge", "Metalloid. Semiconductor, vintage transistor warmth and fuzz.", "Germanium Fuzz", "Vintage, warm, fuzzy", "Transistor warmth", "Mass→Bias; Reactivity→Gain; State→Leakage; Radiance→Tone"},
    {"Arsenic", "As", "Metalloid. Toxic, sharp, metalloid complexity with poisonous overtones.", "Toxic Wavefolder", "Toxic, sharp, complex", "Metalloid poison", "Mass→Toxicity; Reactivity→Fold; State→Asymmetry; Radiance→Harmonics"},
    {"Selenium", "Se", "Nonmetal. Photoconductive, light-sensitive, evolving textures.", "Light Filter", "Photoconductive, sensitive", "Photoconductive", "Mass→Sensitivity; Reactivity→Response; State→Dark current; Radiance→Illumination"},
    {"Bromine", "Br", "Halogen. Liquid at room temp, reddish-brown volatile resonance.", "Volatile Resonator", "Volatile, liquid, reddish", "Bromine liquid", "Mass→Volatility; Reactivity→Vapor pressure; State→Color; Radiance→Density"},
    {"Krypton", "Kr", "Noble gas. Heavy, luminous, rare gas discharge tubes.", "Gas Discharge", "Heavy, luminous, rare", "Krypton glow", "Mass→Pressure; Reactivity→Discharge; State→Color; Radiance→Intensity"},
    {"Rubidium", "Rb", "Alkali metal. Soft, silvery, highly reactive atomic clock precision.", "Atomic Clock", "Precise, atomic, reactive", "Atomic precision", "Mass→Stability; Reactivity→Precision; State→Drift; Radiance→Frequency"},
    {"Strontium", "Sr", "Alkaline earth. Red flame, pyrotechnic, bright crimson resonance.", "Pyrotechnic", "Bright, crimson, pyrotechnic", "Strontium red", "Mass→Brightness; Reactivity→Flame; State→Color purity; Radiance→Intensity"},
    {"Yttrium", "Y", "Transition metal. Rare earth, phosphorescent, CRT glow.", "Phosphor", "Phosphorescent, CRT", "Yttrium phosphor", "Mass→Persistence; Reactivity→Excitation; State→Color; Radiance→Decay"},
    {"Zirconium", "Zr", "Transition metal. Nuclear, corrosion-resistant, high-temp stability.", "Nuclear Filter", "Stable, resistant, nuclear", "Zirconium stability", "Mass→Stability; Reactivity→Resistance; State→Temperature; Radiance→Transparency"},
    {"Niobium", "Nb", "Transition metal. Superconducting, quantum, Josephson junction.", "Superconductor", "Superconducting, quantum", "Quantum coherence", "Mass→Critical temp; Reactivity→Field; State→Coherence; Radiance→Gap"},
    {"Molybdenum", "Mo", "Transition metal. Essential enzyme, high-strength alloy lubricity.", "Lubricious", "Enzymatic, lubricious", "Molybdenum strength", "Mass→Viscosity; Reactivity→Friction; State→Load; Radiance→Wear"},
    {"Technetium", "Tc", "Transition metal. Artificial, radioactive, no stable isotopes.", "Radioactive Decay", "Artificial, radioactive", "Technetium glow", "Mass→Half-life; Reactivity→Decay; State→Emission; Radiance→Activity"},
    {"Ruthenium", "Ru", "Transition metal. Rare, hard, catalytic, wear-resistant.", "Catalytic", "Rare, hard, catalytic", "Ruthenium hardness", "Mass→Hardness; Reactivity→Catalysis; State→Wear; Radiance→Reflectivity"},
    {"Rhodium", "Rh", "Transition metal. Most expensive, ultra-reflective, catalytic.", "Ultra Reflect", "Expensive, reflective", "Rhodium flash", "Mass→Value; Reactivity→Reflection; State→Purity; Radiance→Brilliance"},
    {"Palladium", "Pd", "Transition metal. Hydrogen absorption, catalytic, versatile.", "Hydrogen Sponge", "Absorptive, catalytic", "Palladium absorption", "Mass→Capacity; Reactivity→Absorption; State→Release; Radiance→Diffusion"},
    {"Silver", "Ag", "Transition metal. Highest conductivity, antimicrobial, brilliant white.", "Conductive", "Conductive, antimicrobial", "Silver brilliance", "Mass→Conductivity; Reactivity→Antimicrobial; State→Tarnish; Radiance→Reflectivity"},
    {"Cadmium", "Cd", "Transition metal. Toxic, pigment, quantum dot fluorescence.", "Quantum Dot", "Toxic, fluorescent", "Cadmium pigment", "Mass→Dot size; Reactivity→Emission; State→Color; Radiance→Quantum yield"},
    {"Indium", "In", "Post-transition. Soft, transparent conductor, touchscreen.", "Transparent Cond", "Soft, transparent", "Indium transparency", "Mass→Transparency; Reactivity→Conductivity; State→Flexibility; Radiance→Clarity"},
    {"Tin", "Sn", "Post-transition. Cryogenic superconductor, bronze alloy.", "Bronze Age", "Cryogenic, alloy", "Tin cryogenic", "Mass→Alloy; Reactivity→Superconductivity; State→Phase; Radiance→Transition"},
    {"Antimony", "Sb", "Metalloid. Expands on solidification, flame retardant.", "Expanding", "Expanding, flame-retardant", "Antimony expansion", "Mass→Expansion; Reactivity→Retardant; State→Crystallization; Radiance→Luster"},
    {"Tellurium", "Te", "Metalloid. Semiconductor, photovoltaic, thermoelectric.", "Thermoelectric", "Photovoltaic, semiconductor", "Tellurium semiconductor", "Mass→Seebeck; Reactivity→Photovoltaic; State→Doping; Radiance→Efficiency"},
    {"Iodine", "I", "Halogen. Sublimating, violet vapor, antiseptic, staining.", "Sublimation", "Sublimating, violet", "Iodine vapor", "Mass→Sublimation; Reactivity→Stain; State→Vapor pressure; Radiance→Color"},
    {"Xenon", "Xe", "Noble gas. Heavy, anesthetic, bright flash lamps.", "Flash Lamp", "Heavy, anesthetic", "Xenon flash", "Mass→Density; Reactivity→Anesthesia; State→Flash; Radiance→Intensity"},
    {"Cesium", "Cs", "Alkali metal. Most reactive stable, atomic clock, liquid at 28°C.", "Atomic Fountain", "Reactive, liquid", "Cesium clock", "Mass→Reactivity; Reactivity→Clock; State→Liquid; Radiance→Frequency"},
    {"Barium", "Ba", "Alkaline earth. Heavy, green fireworks, X-ray contrast.", "Green Firework", "Heavy, green", "Barium green", "Mass→Weight; Reactivity→Firework; State→Contrast; Radiance→Color"},
    {"Lanthanum", "La", "Lanthanide. First rare earth, catalytic, optical glass.", "Optical Glass", "Catalytic, optical", "Lanthanum glass", "Mass→Refraction; Reactivity→Catalysis; State→Dispersion; Radiance→Transmission"},
    {"Cerium", "Ce", "Lanthanide. Most abundant, lighter flints, polishing.", "Polishing", "Abundant, polishing", "Cerium polish", "Mass→Abundance; Reactivity→Flint; State→Polish; Radiance→Oxidation"},
    {"Praseodymium", "Pr", "Lanthanide. Green oxide, didymium glass, magnets.", "Didymium", "Green, magnetic", "Praseodymium green", "Mass→Magnetism; Reactivity→Color; State→Glass; Radiance→Absorption"},
    {"Neodymium", "Nd", "Lanthanide. Strongest magnets, laser, glass color.", "Neo Magnet", "Strong, laser", "Neodymium magnet", "Mass→Field; Reactivity→Coercivity; State→Laser; Radiance→Dichroism"},
    {"Promethium", "Pm", "Lanthanide. Radioactive, luminous paint, nuclear battery.", "Nuclear Battery", "Radioactive, luminous", "Promethium glow", "Mass→Decay; Reactivity→Luminescence; State→Power; Radiance→Half-life"},
    {"Samarium", "Sm", "Lanthanide. Cobalt magnets, neutron absorber, optical.", "Neutron Absorb", "Magnetic, absorbing", "Samarium cobalt", "Mass→Magnet; Reactivity→Absorption; State→Optical; Radiance→Thermal"},
    {"Europium", "Eu", "Lanthanide. Red phosphor, TV screens, euro banknotes.", "Red Phosphor", "Red, phosphorescent", "Europium red", "Mass→Emission; Reactivity→Efficiency; State→Color purity; Radiance→Brightness"},
    {"Gadolinium", "Gd", "Lanthanide. MRI contrast, magnetocaloric, highest neutron capture.", "MRI Contrast", "Magnetic, medical", "Gadolinium MRI", "Mass→Magnetocaloric; Reactivity→Contrast; State→Capture; Radiance→Relaxivity"},
    {"Terbium", "Tb", "Lanthanide. Green phosphor, magnetostrictive, sonar.", "Magnetostrict", "Green, sonar", "Terbium green", "Mass→Strain; Reactivity→Field; State→Phosphor; Radiance→Efficiency"},
    {"Dysprosium", "Dy", "Lanthanide. High coercivity, nuclear, data storage.", "Data Storage", "High coercivity", "Dysprosium storage", "Mass→Coercivity; Reactivity→Temperature; State→Storage; Radiance→Density"},
    {"Holmium", "Ho", "Lanthanide. Highest magnetic moment, laser, calibration.", "Magnetic Moment", "Highest magnetic", "Holmium laser", "Mass→Moment; Reactivity→Laser; State→Calibration; Radiance→Power"},
    {"Erbium", "Er", "Lanthanide. Fiber amplifier, pink oxide, 1550nm laser.", "Fiber Amp", "Pink, amplifier", "Erbium fiber", "Mass→Gain; Reactivity→Bandwidth; State→Noise; Radiance→Wavelength"},
    {"Thulium", "Tm", "Lanthanide. Portable X-ray, blue laser, rarest stable.", "Portable X-ray", "Rarest, blue", "Thulium blue", "Mass→Rarity; Reactivity→X-ray; State→Laser; Radiance→Portability"},
    {"Ytterbium", "Yb", "Lanthanide. Stress memory, fiber laser, thermal barrier.", "Stress Memory", "Memory, barrier", "Ytterbium memory", "Mass→Memory; Reactivity→Laser; State→Barrier; Radiance→Thermal"},
    {"Lutetium", "Lu", "Lanthanide. Last, densest, PET scanner, hardest.", "PET Scanner", "Densest, hardest", "Lutetium density", "Mass→Density; Reactivity→Hardness; State→Medical; Radiance→Detection"},
    {"Hafnium", "Hf", "Transition metal. Neutron absorber, nuclear, zirconium twin.", "Nuclear Control", "Neutron, nuclear", "Hafnium control", "Mass→Absorption; Reactivity→Control; State→Twin; Radiance→Stability"},
    {"Tantalum", "Ta", "Transition metal. Capacitor, biocompatible, corrosion proof.", "Capacitor", "Capacitive, bio", "Tantalum cap", "Mass→Capacitance; Reactivity→ESR; State→Biocompatible; Radiance→Reliability"},
    {"Tungsten", "W", "Transition metal. Highest melting, filament, heavy alloy.", "Filament", "Highest melt", "Tungsten filament", "Mass→Melting; Reactivity→Filament; State→Density; Radiance→Incandescence"},
    {"Rhenium", "Re", "Transition metal. Rarest stable, superalloy, catalyst.", "Superalloy", "Rarest, catalyst", "Rhenium alloy", "Mass→Rarity; Reactivity→Catalyst; State→Alloy; Radiance→Temperature"},
    {"Osmium", "Os", "Transition metal. Densest, toxic oxide, fountain pen tips.", "Densest", "Densest, toxic", "Osmium density", "Mass→Density; Reactivity→Toxicity; State→Hardness; Radiance→Reflectivity"},
    {"Iridium", "Ir", "Transition metal. Most corrosion resistant, spark plugs.", "Spark Plug", "Corrosion proof", "Iridium spark", "Mass→Resistance; Reactivity→Spark; State→Durability; Radiance→Intensity"},
    {"Platinum", "Pt", "Transition metal. Catalytic, precious, hydrogenation.", "Catalytic", "Precious, catalytic", "Platinum catalyst", "Mass→Value; Reactivity→Catalysis; State→Purity; Radiance→Prestige"},
    {"Gold", "Au", "Transition metal. Most noble, malleable, eternal, conductive.", "Eternal", "Noble, eternal", "Gold eternal", "Mass→Nobility; Reactivity→Inertness; State→Malleability; Radiance→Conductivity"},
    {"Mercury", "Hg", "Transition metal. Liquid, toxic, amalgam, mirror.", "Liquid Mirror", "Liquid, toxic", "Mercury mirror", "Mass→Liquid; Reactivity→Amalgam; State→Toxicity; Radiance→Reflectivity"},
    {"Thallium", "Tl", "Post-transition. Toxic, soft, infrared optics, rodenticide.", "Infrared", "Toxic, soft", "Thallium IR", "Mass→Toxicity; Reactivity→IR; State→Softness; Radiance→Transmission"},
    {"Lead", "Pb", "Post-transition. Heavy, shielding, soft, ancient pipes.", "Shielding", "Heavy, shielding", "Lead shield", "Mass→Shielding; Reactivity→Softness; State→Toxicity; Radiance→Density"},
    {"Bismuth", "Bi", "Post-transition. Diamagnetic, hopper crystals, pepto-bismol.", "Diamagnetic", "Diamagnetic, crystal", "Bismuth crystal", "Mass→Diamagnetism; Reactivity→Crystal; State→Color; Radiance→Iridescence"},
    {"Polonium", "Po", "Metalloid. Intense alpha, heat source, rare, lethal.", "Alpha Heat", "Intense, lethal", "Polonium heat", "Mass→Activity; Reactivity→Heat; State→Alpha; Radiance→Lethality"},
    {"Astatine", "At", "Halogen. Rarest natural, radioactive, halogen.", "Rarest Halogen", "Rarest, radioactive", "Astatine rarity", "Mass→Rarity; Reactivity→Radioactivity; State→Halogen; Radiance→Half-life"},
    {"Radon", "Rn", "Noble gas. Radioactive, heavy, lung cancer risk.", "Radioactive Gas", "Radioactive, heavy", "Radon gas", "Mass→Density; Reactivity→Radioactivity; State→Decay; Radiance→Risk"},
    {"Francium", "Fr", "Alkali metal. Most reactive, rarest, 22 min half-life.", "Most Reactive", "Most reactive", "Francium extreme", "Mass→Reactivity; Reactivity→Extreme; State→Half-life; Radiance→Rarity"},
    {"Radium", "Ra", "Alkaline earth. Luminous, radioactive, dial paint.", "Luminous", "Luminous, radioactive", "Radium glow", "Mass→Luminescence; Reactivity→Radioactivity; State→Decay; Radiance→History"},
    {"Actinium", "Ac", "Actinide. Radioactive, neutron source, medical.", "Neutron Source", "Radioactive, medical", "Actinium neutron", "Mass→Activity; Reactivity→Neutrons; State→Medical; Radiance→Therapy"},
    {"Thorium", "Th", "Actinide. Nuclear fuel, lantern mantle, abundant.", "Nuclear Fuel", "Abundant, fuel", "Thorium fuel", "Mass→Fertile; Reactivity→Fuel; State→Mantle; Radiance→Energy"},
    {"Protactinium", "Pa", "Actinide. Rare, radioactive, uranium decay.", "Decay Chain", "Rare, decay", "Protactinium decay", "Mass→Rarity; Reactivity→Decay; State→Chain; Radiance→Half-life"},
    {"Uranium", "U", "Actinide. Fissile, nuclear weapons, power, depleted.", "Fissile", "Fissile, power", "Uranium power", "Mass→Enrichment; Reactivity→Fission; State→Depleted; Radiance→Criticality"},
    {"Neptunium", "Np", "Actinide. Transuranic, plutonium precursor, neutron.", "Precursor", "Transuranic", "Neptunium trans", "Mass→Transuranic; Reactivity→Precursor; State→Neutron; Radiance→Decay"},
    {"Plutonium", "Pu", "Actinide. Weapons grade, MOX fuel, 24k year half-life.", "Weapons Grade", "Weapons, fuel", "Plutonium weapon", "Mass→Grade; Reactivity→Criticality; State→MOX; Radiance→Half-life"}
};

ElementDetailView::ElementDetailView(const VSTGUI::CRect& size)
    : VSTGUI::CViewContainer(size)
    , backgroundColor(0x12, 0x12, 0x16, 0xFF)
    , textColor(0xF0, 0xF0, 0xF0, 0xFF)
    , secondaryTextColor(0xB4, 0xB4, 0xBE, 0xFF)
    , accentColor(0x00, 0x7A, 0xCC, 0xFF) {
    
    setBackgroundColor(backgroundColor);
    setMouseEnabled(true);
    setMouseableArea(size);
    
    createLabels();
    createKnobs();
}

ElementDetailView::~ElementDetailView() = default;

void ElementDetailView::setElement(uint8_t atomicNumber) {
    atomicNumber = std::clamp(atomicNumber, uint8_t(1), uint8_t(94));
    if (currentElement != atomicNumber) {
        currentElement = atomicNumber;
        updateContent();
        layoutContent();
        invalid();
    }
}

void ElementDetailView::draw(VSTGUI::CDrawContext* context) {
    VSTGUI::CViewContainer::draw(context);
    
    // Draw background
    VSTGUI::CRect viewRect = getViewSize();
    context->setFillColor(backgroundColor);
    context->drawRect(viewRect, VSTGUI::kDrawFilled);
}

void ElementDetailView::updateContent() {
    const ElementDetailData& data = elementDetails[currentElement];
    const ElementData& elemData = PeriodicTableView::getElementData(currentElement);
    
    char buffer[256];
    
    // Name and symbol
    snprintf(buffer, sizeof(buffer), "%s (%s)", data.name, data.symbol);
    if (nameLabel) nameLabel->setText(VSTGUI::UTF8String(buffer));
    
    // Atomic number and category
    snprintf(buffer, sizeof(buffer), "Atomic Number: %d  |  Category: %s", 
             currentElement, getCategoryString(elemData.category).c_str());
    if (atomicNumberLabel) atomicNumberLabel->setText(VSTGUI::UTF8String(buffer));
    
    // Description
    if (descriptionLabel) descriptionLabel->setText(VSTGUI::UTF8String(data.description));
    
    // Signature FX
    snprintf(buffer, sizeof(buffer), "Signature FX: %s", data.signatureFx);
    if (signatureFxLabel) signatureFxLabel->setText(VSTGUI::UTF8String(buffer));
    
    // Human feel
    snprintf(buffer, sizeof(buffer), "Human Feel: %s", data.humanFeel);
    if (humanFeelLabel) humanFeelLabel->setText(VSTGUI::UTF8String(buffer));
    
    // Orchestral color
    snprintf(buffer, sizeof(buffer), "Orchestral Color: %s", data.orchestralColor);
    if (orchestralColorLabel) orchestralColorLabel->setText(VSTGUI::UTF8String(buffer));
    
    // DSP Mapping
    snprintf(buffer, sizeof(buffer), "DSP Mapping: %s", data.dspMapping);
    if (dspMappingLabel) dspMappingLabel->setText(VSTGUI::UTF8String(buffer));
    
    // Update knob labels with element-specific info
    if (massKnob) massKnob->setAccessibilityName(std::string(data.name) + " Mass");
    if (reactivityKnob) reactivityKnob->setAccessibilityName(std::string(data.name) + " Reactivity");
    if (stateKnob) stateKnob->setAccessibilityName(std::string(data.name) + " State");
    if (radianceKnob) radianceKnob->setAccessibilityName(std::string(data.name) + " Radiance");
}

std::string ElementDetailView::getCategoryString(ElementCategory cat) {
    switch (cat) {
        case ElementCategory::AlkaliMetal: return "Alkali Metal";
        case ElementCategory::AlkalineEarthMetal: return "Alkaline Earth Metal";
        case ElementCategory::TransitionMetal: return "Transition Metal";
        case ElementCategory::PostTransitionMetal: return "Post-Transition Metal";
        case ElementCategory::Metalloid: return "Metalloid";
        case ElementCategory::Nonmetal: return "Nonmetal";
        case ElementCategory::Halogen: return "Halogen";
        case ElementCategory::NobleGas: return "Noble Gas";
        case ElementCategory::Lanthanide: return "Lanthanide";
        case ElementCategory::Actinide: return "Actinide";
    }
    return "Unknown";
}

void ElementDetailView::createLabels() {
    VSTGUI::CRect viewSize = getViewSize();
    int32_t margin = 20;
    int32_t lineHeight = 28;
    int32_t currentY = margin;
    int32_t labelWidth = viewSize.getWidth() - 2 * margin;
    
    // Fonts
    VSTGUI::CFontRef titleFont = VSTGUI::kNormalFontBig;
    VSTGUI::CFontRef labelFont = VSTGUI::kNormalFont;
    VSTGUI::CFontRef smallFont = VSTGUI::kNormalFontSmall;
    
    // Name and symbol
    nameLabel = VSTGUIUniquePtr<VSTGUI::CTextLabel>(new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, viewSize.right - margin, currentY + 30), VSTGUI::UTF8String("")));
    nameLabel->setFont(titleFont);
    nameLabel->setFontColor(textColor);
    nameLabel->remember();
    addView(nameLabel.get());
    currentY += 35;
    
    // Atomic number and category
    atomicNumberLabel = VSTGUIUniquePtr<VSTGUI::CTextLabel>(new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, viewSize.right - margin, currentY + lineHeight), VSTGUI::UTF8String("")));
    atomicNumberLabel->setFont(labelFont);
    atomicNumberLabel->setFontColor(secondaryTextColor);
    atomicNumberLabel->remember();
    addView(atomicNumberLabel.get());
    currentY += lineHeight + 5;
    
    // Description
    descriptionLabel = VSTGUIUniquePtr<VSTGUI::CTextLabel>(new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, viewSize.right - margin, currentY + 60), VSTGUI::UTF8String("")));
    descriptionLabel->setFont(smallFont);
    descriptionLabel->setFontColor(textColor);
    descriptionLabel->remember();
    addView(descriptionLabel.get());
    currentY += 65;
    
    // Signature FX
    signatureFxLabel = VSTGUIUniquePtr<VSTGUI::CTextLabel>(new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, viewSize.right - margin, currentY + lineHeight), VSTGUI::UTF8String("")));
    signatureFxLabel->setFont(smallFont);
    signatureFxLabel->setFontColor(accentColor);
    signatureFxLabel->remember();
    addView(signatureFxLabel.get());
    currentY += lineHeight;
    
    // Human feel
    humanFeelLabel = VSTGUIUniquePtr<VSTGUI::CTextLabel>(new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, viewSize.right - margin, currentY + lineHeight), VSTGUI::UTF8String("")));
    humanFeelLabel->setFont(smallFont);
    humanFeelLabel->setFontColor(secondaryTextColor);
    humanFeelLabel->remember();
    addView(humanFeelLabel.get());
    currentY += lineHeight;
    
    // Orchestral color
    orchestralColorLabel = VSTGUIUniquePtr<VSTGUI::CTextLabel>(new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, viewSize.right - margin, currentY + lineHeight), VSTGUI::UTF8String("")));
    orchestralColorLabel->setFont(smallFont);
    orchestralColorLabel->setFontColor(secondaryTextColor);
    orchestralColorLabel->remember();
    addView(orchestralColorLabel.get());
    currentY += lineHeight;
    
    // DSP Mapping
    dspMappingLabel = VSTGUIUniquePtr<VSTGUI::CTextLabel>(new VSTGUI::CTextLabel(VSTGUI::CRect(margin, currentY, viewSize.right - margin, currentY + 60), VSTGUI::UTF8String("")));
    dspMappingLabel->setFont(smallFont);
    dspMappingLabel->setFontColor(accentColor);
    dspMappingLabel->remember();
    addView(dspMappingLabel.get());
    currentY += 70;
}

void ElementDetailView::createKnobs() {
    // Enlarged macro knobs for the element
    int32_t knobSize = 80;
    int32_t startX = 20;
    int32_t startY = 450;
    int32_t spacing = 10;
    
    massKnob = VSTGUIUniquePtr<KnobControl>(new KnobControl(
        VSTGUI::CRect(startX, startY, startX + 80, startY + 80),
        controlListener, 2, "Mass"
    ));
    massKnob->setValueNormalized(0.5f);
    massKnob->setShowValue(true);
    massKnob->setValueFormat(KnobControl::ValueFormat::Linear);
    massKnob->remember();
    addView(massKnob.get());
    
    reactivityKnob = VSTGUIUniquePtr<KnobControl>(new KnobControl(
        VSTGUI::CRect(startX + 90, startY, startX + 170, startY + 80),
        controlListener, 3, "Reactivity"
    ));
    reactivityKnob->setValueNormalized(0.5f);
    reactivityKnob->setShowValue(true);
    reactivityKnob->setValueFormat(KnobControl::ValueFormat::Linear);
    reactivityKnob->remember();
    addView(reactivityKnob.get());
    
    stateKnob = VSTGUIUniquePtr<KnobControl>(new KnobControl(
        VSTGUI::CRect(startX + 180, startY, startX + 260, startY + 80),
        controlListener, 4, "State"
    ));
    stateKnob->setValueNormalized(0.5f);
    stateKnob->setShowValue(true);
    stateKnob->setValueFormat(KnobControl::ValueFormat::Linear);
    stateKnob->remember();
    addView(stateKnob.get());
    
    radianceKnob = VSTGUIUniquePtr<KnobControl>(new KnobControl(
        VSTGUI::CRect(startX + 270, startY, startX + 350, startY + 80),
        controlListener, 5, "Radiance"
    ));
    radianceKnob->setValueNormalized(0.5f);
    radianceKnob->setShowValue(true);
    radianceKnob->setValueFormat(KnobControl::ValueFormat::Linear);
    radianceKnob->remember();
    addView(radianceKnob.get());
}

void ElementDetailView::layoutContent() {
    // Labels are already positioned in createLabels
    // Knobs are positioned in createKnobs
}

} // namespace PeriodicInstruments