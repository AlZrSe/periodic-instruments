//! Benchmarks for VoiceManager and full synthesis pipeline
//!
//! Run with: cargo bench --bench voice_manager

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use periodic_instruments::core::element_config::{MacroKnobs, VoiceParams};
use periodic_instruments::core::engine::{EngineKind, VoiceEngine};
use periodic_instruments::core::engine_factory::create_engine;
use periodic_instruments::core::voice_manager::{MidiEvent, VoiceManager};
use periodic_instruments::elements::factory::create_patch;
use periodic_instruments::elements::registry::ElementRegistry;
use periodic_instruments::fx::chain::{EffectChainConfig, EffectType};
use periodic_instruments::fx::processor::EffectsProcessor;

// ============================================================================
// Test utilities and setup helpers
// ============================================================================

/// Create a VoiceManager with 64 voices allocated and engines initialized
fn setup_vm_64_voices(sample_rate: f32) -> VoiceManager {
    let mut vm = VoiceManager::with_sample_rate(sample_rate);
    let events: Vec<MidiEvent> = (0..64)
        .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
        .collect();
    vm.handle_midi_events(&events);
    // Trigger note_on for all engines
    let spec = ElementRegistry::get(1).unwrap();
    let patch = create_patch(spec, MacroKnobs::DEFAULT);
    let voice_params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);
    vm.trigger_engine_note_on(&voice_params);
    vm
}

/// Create a VoiceManager with single voice allocated
fn setup_vm_single_voice(sample_rate: f32, element: u8) -> VoiceManager {
    let mut vm = VoiceManager::with_sample_rate(sample_rate);
    vm.set_element(element);
    let events: Vec<MidiEvent> = vec![MidiEvent::note_on(0, 69, 127)]; // A4
    vm.handle_midi_events(&events);
    let spec = ElementRegistry::get(element).unwrap_or_else(|| ElementRegistry::get(1).unwrap());
    let patch = create_patch(spec, MacroKnobs::DEFAULT);
    let voice_params = VoiceParams::from_patch(patch, MacroKnobs::DEFAULT);
    vm.trigger_engine_note_on(&voice_params);
    vm
}

/// Create VoiceParams for a given element
fn voice_params_for_element(element: u8) -> VoiceParams {
    let spec = ElementRegistry::get(element).unwrap_or_else(|| ElementRegistry::get(1).unwrap());
    let patch = create_patch(spec, MacroKnobs::DEFAULT);
    VoiceParams::from_patch(patch, MacroKnobs::DEFAULT)
}

/// Get the first active voice's engine mutably for direct benchmarking
fn get_first_active_engine(vm: &mut VoiceManager) -> Option<&mut Box<dyn VoiceEngine>> {
    for voice in vm.iter_active_mut() {
        return voice.engine.as_mut();
    }
    None
}

/// Create a full EffectsProcessor with 5 slots (worst case)
fn create_worst_case_fx_processor(sample_rate: f32) -> EffectsProcessor {
    let config = EffectChainConfig {
        slots: [
            EffectType::Distortion,
            EffectType::Chorus,
            EffectType::Delay,
            EffectType::Reverb,
            EffectType::Compressor,
        ],
        macro_routing: Default::default(),
        bypass: [false; 5],
    };
    EffectsProcessor::new(config, sample_rate)
}

// ============================================================================
// Benchmarks: Voice Iteration & Allocation (existing, kept for continuity)
// ============================================================================

fn bench_voice_iteration_64_voices(c: &mut Criterion) {
    let mut group = c.benchmark_group("voice_iteration");

    let mut vm = VoiceManager::new();
    let events: Vec<MidiEvent> = (0..64)
        .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
        .collect();
    vm.handle_midi_events(&events);

    group.bench_function("iter_64_voices", |b| {
        b.iter(|| {
            for voice in vm.iter_active() {
                let _note = black_box(voice.note);
                let _velocity = black_box(voice.velocity);
                let _release = black_box(voice.release_phase);
            }
        })
    });

    group.bench_function("iter_mut_64_voices", |b| {
        b.iter(|| {
            for voice in vm.iter_active_mut() {
                let _note = black_box(voice.note);
                let _velocity = black_box(voice.velocity);
                let _release = black_box(voice.release_phase);
            }
        })
    });

    group.finish();
}

fn bench_voice_allocation(c: &mut Criterion) {
    let mut group = c.benchmark_group("voice_allocation");

    group.bench_function("allocate_1000", |b| {
        b.iter(|| {
            let mut vm = VoiceManager::new();
            for i in 0..1000 {
                let note = (i % 128) as u8;
                vm.handle_midi_events(&[MidiEvent::note_on(0, note, 100)]);
                if i >= 64 {
                    vm.handle_midi_events(&[MidiEvent::note_off(0, note)]);
                }
            }
        })
    });

    let events: Vec<MidiEvent> = (0..64)
        .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
        .collect();
    group.bench_function("allocate_64_single_block", |b| {
        b.iter(|| {
            let mut vm = VoiceManager::new();
            vm.handle_midi_events(&events);
        })
    });

    group.finish();
}

fn bench_midi_event_handling(c: &mut Criterion) {
    let mut group = c.benchmark_group("midi_handling");

    let events: Vec<MidiEvent> = (0..128)
        .map(|i| {
            let channel = (i % 16) as u8;
            let note = (i % 128) as u8;
            if i % 3 == 0 {
                MidiEvent::note_on(channel, note, 100)
            } else if i % 3 == 1 {
                MidiEvent::note_off(channel, note)
            } else {
                MidiEvent::cc(channel, 64, 127)
            }
        })
        .collect();
    group.bench_function("128_events_per_block", |b| {
        b.iter(|| {
            let mut vm = VoiceManager::new();
            vm.handle_midi_events(&events);
        })
    });

    let mut vm = VoiceManager::new();
    let note_on_events: Vec<MidiEvent> = (0..64)
        .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
        .collect();
    vm.handle_midi_events(&note_on_events);

    let sustain_down = MidiEvent::cc(0, 64, 127);
    let note_off_events: Vec<MidiEvent> = (0..64)
        .map(|i| MidiEvent::note_off(0, 60 + i as u8))
        .collect();
    let sustain_up = MidiEvent::cc(0, 64, 0);

    group.bench_function("sustain_pedal_64_voices", |b| {
        b.iter(|| {
            vm.handle_midi_events(&[sustain_down]);
            vm.handle_midi_events(&note_off_events);
            vm.handle_midi_events(&[sustain_up]);
            vm.handle_midi_events(&[MidiEvent::cc(0, 123, 0)]); // panic
            vm.handle_midi_events(&note_on_events);
        })
    });

    group.finish();
}

fn bench_voice_stealing(c: &mut Criterion) {
    let mut group = c.benchmark_group("voice_stealing");

    let fill_events: Vec<MidiEvent> = (0..64)
        .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
        .collect();
    let steal_event = MidiEvent::note_on(0, 127, 100);

    group.bench_function("steal_after_64", |b| {
        b.iter(|| {
            let mut vm = VoiceManager::new();
            vm.handle_midi_events(&fill_events);
            vm.handle_midi_events(&[steal_event]);
        })
    });

    group.finish();
}

// ============================================================================
// Benchmarks: Single Voice Render (US-016-002)
// ============================================================================

fn bench_single_voice_render(c: &mut Criterion) {
    let mut group = c.benchmark_group("single_voice_render");
    group.sample_size(100); // More samples for stable single-voice measurement

    // Test representative elements
    for element in [1, 26, 94] {
        // H (AlkaliMetal), Fe (TransitionMetal), Pu (Actinide)
        let element_name = match element {
            1 => "H_AlkaliMetal_Subtractive",
            26 => "Fe_TransitionMetal_Subtractive", // TransitionMetal maps to Subtractive per engine_factory
            94 => "Pu_Actinide_Granular",
            _ => "Unknown",
        };

        let mut vm = setup_vm_single_voice(48000.0, element);
        let voice_params = voice_params_for_element(element);
        let mut stereo_buffer = vec![0.0f32; 128 * 2]; // 128-sample block, stereo interleaved

        // Get the active voice's engine using helper
        let engine = get_first_active_engine(&mut vm).unwrap();

        group.bench_with_input(
            BenchmarkId::new("render_block_128", element_name),
            &element,
            |b, _| {
                b.iter(|| {
                    engine.render_block(
                        black_box(&mut stereo_buffer),
                        black_box(&voice_params),
                        black_box(128),
                    );
                })
            },
        );
    }

    group.finish();
}

// ============================================================================
// Benchmarks: 64-Voice Render at Multiple Block Sizes (US-016-002)
// ============================================================================

fn bench_64_voice_render(c: &mut Criterion) {
    let mut group = c.benchmark_group("64_voice_render");

    for block_size in [64, 128, 256, 512] {
        let mut vm = setup_vm_64_voices(48000.0);
        let voice_params = voice_params_for_element(1); // Hydrogen (Subtractive)

        let mut output_l = vec![0.0f32; block_size];
        let mut output_r = vec![0.0f32; block_size];
        let mut stereo_buffer = vec![0.0f32; block_size * 2];

        group.bench_with_input(
            BenchmarkId::new("render_voices", block_size),
            &block_size,
            |b, &_block_size| {
                b.iter(|| {
                    // Get smoothed parameters (simulate processor)
                    let gain = 1.0f32;
                    let macros = [0.5f32, 0.5, 0.5, 0.5];
                    let mut voice_params = voice_params.clone();
                    voice_params.master_gain = gain;
                    voice_params.mass = macros[0];
                    voice_params.reactivity = macros[1];
                    voice_params.state = macros[2];
                    voice_params.radiance = macros[3];

                    // Trigger note_on for active voices (simulate processor.render_voices)
                    vm.trigger_engine_note_on(&voice_params);

                    // Render each active voice
                    for voice in vm.iter_active_mut() {
                        if let Some(engine) = &mut voice.engine {
                            engine.render_block(
                                black_box(&mut stereo_buffer),
                                black_box(&voice_params),
                                black_box(block_size),
                            );

                            // Add to output buffers
                            for i in 0..block_size {
                                output_l[i] += stereo_buffer[i * 2];
                                output_r[i] += stereo_buffer[i * 2 + 1];
                            }
                        }
                    }

                    // Trigger note_off for release voices
                    vm.trigger_engine_note_off();
                    vm.advance_block();

                    black_box(&output_l);
                    black_box(&output_r);
                })
            },
        );
    }

    group.finish();
}

// ============================================================================
// Benchmarks: Engine Render per Category Representative (US-016-002)
// ============================================================================

fn bench_engine_render_per_category(c: &mut Criterion) {
    let mut group = c.benchmark_group("engine_render_per_category");
    group.sample_size(100);

    let block_size = 128;
    let mut stereo_buffer = vec![0.0f32; block_size * 2];
    let voice_params = voice_params_for_element(1); // Use Hydrogen params as baseline

    // H (1) - AlkaliMetal -> Subtractive
    let mut engine_h = create_engine(EngineKind::Subtractive, 48000.0, None);
    engine_h.note_on(69, 127, &voice_params); // A4
    group.bench_function("Subtractive_H_AlkaliMetal", |b| {
        b.iter(|| {
            engine_h.render_block(
                black_box(&mut stereo_buffer),
                black_box(&voice_params),
                black_box(block_size),
            )
        })
    });

    // Fe (26) - TransitionMetal -> Subtractive (per engine_factory mapping)
    let mut engine_fe = create_engine(EngineKind::Subtractive, 48000.0, None);
    engine_fe.note_on(69, 127, &voice_params);
    group.bench_function("Subtractive_Fe_TransitionMetal", |b| {
        b.iter(|| {
            engine_fe.render_block(
                black_box(&mut stereo_buffer),
                black_box(&voice_params),
                black_box(block_size),
            )
        })
    });

    // Pu (94) - Actinide -> Granular (stub)
    let mut engine_pu = create_engine(EngineKind::Granular, 48000.0, None);
    engine_pu.note_on(69, 127, &voice_params);
    group.bench_function("Granular_Pu_Actinide", |b| {
        b.iter(|| {
            engine_pu.render_block(
                black_box(&mut stereo_buffer),
                black_box(&voice_params),
                black_box(block_size),
            )
        })
    });

    // Also test FM (Metalloid/Lanthanide)
    let mut engine_fm = create_engine(EngineKind::FM, 48000.0, None);
    engine_fm.note_on(69, 127, &voice_params);
    group.bench_function("FM_Metalloid_Lanthanide", |b| {
        b.iter(|| {
            engine_fm.render_block(
                black_box(&mut stereo_buffer),
                black_box(&voice_params),
                black_box(block_size),
            )
        })
    });

    group.finish();
}

// ============================================================================
// Benchmarks: FX Chain Worst Case (5 Slots) (US-016-002)
// ============================================================================

fn bench_fx_chain_worst_case(c: &mut Criterion) {
    let mut group = c.benchmark_group("fx_chain_worst_case");

    for block_size in [64, 128, 256, 512] {
        let mut fx_processor = create_worst_case_fx_processor(48000.0);
        let mut input = vec![0.0f32; block_size * 2];
        let mut output = vec![0.0f32; block_size * 2];

        // Fill with test signal (sine wave)
        for i in 0..block_size {
            let phase = 2.0 * std::f32::consts::PI * 440.0 * (i as f32 / 48000.0);
            let sample = phase.sin() * 0.5;
            input[i * 2] = sample;
            input[i * 2 + 1] = sample;
        }

        group.bench_with_input(
            BenchmarkId::new("process_5_slots", block_size),
            &block_size,
            |b, &_block_size| {
                b.iter(|| {
                    fx_processor.process(black_box(&mut input), black_box(&mut output));
                    black_box(&output);
                })
            },
        );
    }

    group.finish();
}

// ============================================================================
// Benchmarks: Full Process Callback (US-016-002)
// ============================================================================

fn bench_full_process_callback(c: &mut Criterion) {
    let mut group = c.benchmark_group("full_process_callback");

    for block_size in [64, 128, 256, 512] {
        // Create a simulated processor state
        let mut vm = setup_vm_64_voices(48000.0);
        let mut fx_processor = create_worst_case_fx_processor(48000.0);
        let voice_params = voice_params_for_element(1);

        let mut output_l = vec![0.0f32; block_size];
        let mut output_r = vec![0.0f32; block_size];
        let mut stereo_buffer = vec![0.0f32; block_size * 2];
        let mut fx_input = vec![0.0f32; block_size * 2];
        let mut fx_output = vec![0.0f32; block_size * 2];

        // Simulated MIDI events per block (typical load)
        let midi_events: Vec<MidiEvent> = (0..10)
            .map(|i| {
                if i % 2 == 0 {
                    MidiEvent::note_on(0, 60 + i as u8, 100)
                } else {
                    MidiEvent::note_off(0, 60 + i as u8)
                }
            })
            .collect();

        group.bench_with_input(
            BenchmarkId::new("process_block", block_size),
            &block_size,
            |b, &_block_size| {
                b.iter(|| {
                    // 1. Process MIDI events (simulate process_midi_events)
                    vm.handle_midi_events(&midi_events);

                    // 2. Drain param events (simulate drain_param_events)
                    // (No param events in this bench)

                    // 3. Sync host params (simulate sync_host_params)
                    // (No host params changes in this bench)

                    // 4. Get smoothed parameters
                    let gain = 1.0f32;
                    let macros = [0.5f32, 0.5, 0.5, 0.5];
                    let mut vp = voice_params.clone();
                    vp.master_gain = gain;
                    vp.mass = macros[0];
                    vp.reactivity = macros[1];
                    vp.state = macros[2];
                    vp.radiance = macros[3];

                    // 5. Trigger engine note_on for active voices
                    vm.trigger_engine_note_on(&vp);

                    // 6. Render all active voices
                    for voice in vm.iter_active_mut() {
                        if let Some(engine) = &mut voice.engine {
                            engine.render_block(
                                black_box(&mut stereo_buffer),
                                black_box(&vp),
                                black_box(block_size),
                            );

                            for i in 0..block_size {
                                output_l[i] += stereo_buffer[i * 2];
                                output_r[i] += stereo_buffer[i * 2 + 1];
                            }
                        }
                    }

                    // 7. Trigger engine note_off for release voices
                    vm.trigger_engine_note_off();

                    // 8. Advance voice manager (release envelopes, etc.)
                    vm.advance_block();

                    // 9. Copy to FX input buffer (interleaved)
                    for i in 0..block_size {
                        fx_input[i * 2] = output_l[i];
                        fx_input[i * 2 + 1] = output_r[i];
                    }

                    // 10. Process FX chain (5 slots worst case)
                    fx_processor.process(black_box(&mut fx_input), black_box(&mut fx_output));

                    // 11. Copy back to output
                    for i in 0..block_size {
                        output_l[i] = fx_output[i * 2];
                        output_r[i] = fx_output[i * 2 + 1];
                    }

                    black_box(&output_l);
                    black_box(&output_r);
                })
            },
        );
    }

    group.finish();
}

// ============================================================================
// Benchmarks: Element Switch (US-016-002)
// ============================================================================

fn bench_element_switch(c: &mut Criterion) {
    let mut group = c.benchmark_group("element_switch");

    // Switch between categories: AlkaliMetal(Subtractive) <-> TransitionMetal(Subtractive) <-> Actinide(Granular)
    let element_pairs = [
        (1, 26, "H_to_Fe"), // AlkaliMetal -> TransitionMetal (both Subtractive, no engine swap)
        (1, 94, "H_to_Pu"), // AlkaliMetal -> Actinide (Subtractive -> Granular, engine swap)
        (26, 94, "Fe_to_Pu"), // TransitionMetal -> Actinide (Subtractive -> Granular, engine swap)
    ];

    for (from_elem, to_elem, name) in element_pairs {
        let mut vm = setup_vm_64_voices(48000.0);
        // Ensure we start at from_elem
        vm.set_element(from_elem);

        group.bench_with_input(
            BenchmarkId::new("set_element", name),
            &(from_elem, to_elem),
            |b, &(_elem_from, elem_to)| {
                b.iter(|| {
                    // Switch element (this is what processor.update_element_if_changed does)
                    let _ = vm.set_element(black_box(elem_to));
                    // Note: In real processor, this would be followed by creating new VoiceParams
                    // and calling trigger_engine_note_on on next block
                    black_box(&vm);
                })
            },
        );
    }

    group.finish();
}

// ============================================================================
// Criterion main
// ============================================================================

criterion_group!(
    benches,
    bench_voice_iteration_64_voices,
    bench_voice_allocation,
    bench_midi_event_handling,
    bench_voice_stealing,
    bench_single_voice_render,
    bench_64_voice_render,
    bench_engine_render_per_category,
    bench_fx_chain_worst_case,
    bench_full_process_callback,
    bench_element_switch
);

criterion_main!(benches);
