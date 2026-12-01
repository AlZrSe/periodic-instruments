//! Benchmarks for VoiceManager
//!
//! Run with: cargo bench --bench voice_manager

use criterion::{black_box, criterion_group, criterion_main, BenchmarkId, Criterion};
use periodic_instruments::core::voice_manager::{MidiEvent, VoiceManager, MAX_VOICES};

fn bench_voice_iteration_64_voices(c: &mut Criterion) {
    let mut group = c.benchmark_group("voice_iteration");
    
    // Setup: allocate 64 voices
    let mut vm = VoiceManager::new();
    let events: Vec<MidiEvent> = (0..64)
        .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
        .collect();
    vm.handle_midi_events(&events);
    
    // Benchmark iterating over 64 active voices (simulating DSP render loop)
    group.bench_function("iter_64_voices", |b| {
        b.iter(|| {
            for voice in vm.iter_active() {
                // Simulate DSP work: read note, velocity, release_phase
                let _note = black_box(voice.note);
                let _velocity = black_box(voice.velocity);
                let _release = black_box(voice.release_phase);
            }
        })
    });
    
    group.bench_function("iter_mut_64_voices", |b| {
        b.iter(|| {
            for voice in vm.iter_active_mut() {
                // Simulate DSP work: read/write voice state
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
    
    // Benchmark allocating voices one at a time
    group.bench_function("allocate_1000", |b| {
        b.iter(|| {
            let mut vm = VoiceManager::new();
            for i in 0..1000 {
                let note = (i % 128) as u8;
                vm.handle_midi_events(&[MidiEvent::note_on(0, note, 100)]);
                if i >= 64 {
                    // After 64, stealing kicks in
                    vm.handle_midi_events(&[MidiEvent::note_off(0, note)]);
                }
            }
        })
    });
    
    // Benchmark allocating 64 voices in one block
    group.bench_function("allocate_64_single_block", |b| {
        let events: Vec<MidiEvent> = (0..64)
            .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
            .collect();
        b.iter(|| {
            let mut vm = VoiceManager::new();
            vm.handle_midi_events(&events);
        })
    });
    
    group.finish();
}

fn bench_midi_event_handling(c: &mut Criterion) {
    let mut group = c.benchmark_group("midi_handling");
    
    // Benchmark handling 128 events per block (typical high-load scenario)
    group.bench_function("128_events_per_block", |b| {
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
        b.iter(|| {
            let mut vm = VoiceManager::new();
            vm.handle_midi_events(&events);
        })
    });
    
    // Benchmark sustain pedal with many voices
    group.bench_function("sustain_pedal_64_voices", |b| {
        let mut vm = VoiceManager::new();
        // Pre-allocate 64 voices
        let note_on_events: Vec<MidiEvent> = (0..64)
            .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
            .collect();
        vm.handle_midi_events(&note_on_events);
        
        let sustain_down = MidiEvent::cc(0, 64, 127);
        let note_off_events: Vec<MidiEvent> = (0..64)
            .map(|i| MidiEvent::note_off(0, 60 + i as u8))
            .collect();
        let sustain_up = MidiEvent::cc(0, 64, 0);
        
        b.iter(|| {
            vm.handle_midi_events(&[sustain_down]);
            vm.handle_midi_events(&note_off_events);
            vm.handle_midi_events(&[sustain_up]);
            // Reset for next iteration
            vm.handle_midi_events(&[MidiEvent::cc(0, 123, 0)]); // panic
            vm.handle_midi_events(&note_on_events);
        })
    });
    
    group.finish();
}

fn bench_voice_stealing(c: &mut Criterion) {
    let mut group = c.benchmark_group("voice_stealing");
    
    // Benchmark stealing scenario: fill 64 voices, then steal
    group.bench_function("steal_after_64", |b| {
        let fill_events: Vec<MidiEvent> = (0..64)
            .map(|i| MidiEvent::note_on(0, 60 + i as u8, 100))
            .collect();
        let steal_event = MidiEvent::note_on(0, 127, 100);
        
        b.iter(|| {
            let mut vm = VoiceManager::new();
            vm.handle_midi_events(&fill_events);
            vm.handle_midi_events(&[steal_event]);
        })
    });
    
    group.finish();
}

criterion_group!(
    benches,
    bench_voice_iteration_64_voices,
    bench_voice_allocation,
    bench_midi_event_handling,
    bench_voice_stealing
);
criterion_main!(benches);