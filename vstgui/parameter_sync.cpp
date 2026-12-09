//
// Parameter Sync Implementation
//

#include "parameter_sync.h"

#include <array>
#include <cstring>

namespace PeriodicInstruments {

// Parameter info for host (matching Rust side)
static const ParameterSync::ParameterInfo parameterInfos[kNumParameters] = {
    // Master Gain
    {
        "Master Gain", "dB",
        0.0f, 2.0f, 1.0f,
        0, // continuous
        true
    },
    // Element Selector
    {
        "Element Selector", "",
        1.0f, 94.0f, 1.0f,
        94, // discrete steps (1-94)
        true
    },
    // Mass
    {
        "Mass", "",
        0.0f, 1.0f, 0.5f,
        0, // continuous
        true
    },
    // Reactivity
    {
        "Reactivity", "",
        0.0f, 1.0f, 0.5f,
        0, // continuous
        true
    },
    // State
    {
        "State", "",
        0.0f, 1.0f, 0.5f,
        0, // continuous
        true
    },
    // Radiance
    {
        "Radiance", "",
        0.0f, 1.0f, 0.5f,
        0, // continuous
        true
    }
};

ParameterSync::ParameterSync() {
    // Initialize parameter values to defaults
    parameterValues[0].store(0.5f); // Master Gain (normalized)
    parameterValues[1].store(0.0f); // Element Selector (normalized: Hydrogen)
    parameterValues[2].store(0.5f); // Mass
    parameterValues[3].store(0.5f); // Reactivity
    parameterValues[4].store(0.5f); // State
    parameterValues[5].store(0.5f); // Radiance
}

ParameterSync::~ParameterSync() = default;

void ParameterSync::initialize(void* rustParameterInterface) {
    rustInterface = rustParameterInterface;
}

void ParameterSync::sendParameterChange(int32_t paramID, float normalizedValue) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    
    // Update local atomic value
    parameterValues[paramID].store(normalizedValue);
    
    // Queue for Rust callback
    uiToHostQueue.pushFromUI(paramID, normalizedValue, false, false);
}

void ParameterSync::sendParameterBeginEdit(int32_t paramID) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    uiToHostQueue.pushFromUI(paramID, 0.0f, true, false);
}

void ParameterSync::sendParameterEndEdit(int32_t paramID) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    uiToHostQueue.pushFromUI(paramID, 0.0f, false, true);
}

void ParameterSync::updateParameterFromHost(int32_t paramID, float normalizedValue) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    
    // Update local atomic value
    parameterValues[paramID].store(normalizedValue);
    
    // Queue for UI update
    hostToUIQueue.pushFromAudio(paramID, normalizedValue);
}

void ParameterSync::processUpdates() {
    processHostToUIUpdates();
    processUIToHostUpdates();
}

void ParameterSync::processHostToUIUpdates() {
    ParameterQueue::ParameterChange change;
    while (hostToUIQueue.popFromAudio(change)) {
        // Update UI controls - would be called from UI thread
        // The actual UI update happens in the editor's parameter sync
    }
}

void ParameterSync::processUIToHostUpdates() {
    ParameterQueue::ParameterChange change;
    while (uiToHostQueue.popFromUI(change)) {
        // Call Rust callback
        if (rustInterface) {
            // Rust callback would be called here
            // For now, just log
        }
    }
}

float ParameterSync::getParameterValue(int32_t paramID) const {
    if (paramID < 0 || paramID >= kNumParameters) return 0.0f;
    return parameterValues[paramID].load(std::memory_order_relaxed);
}

void ParameterSync::setAllParameterValues(const std::array<float, kNumParameters>& values) {
    for (int i = 0; i < kNumParameters; ++i) {
        parameterValues[i].store(values[i]);
    }
}

const ParameterSync::ParameterInfo& ParameterSync::getParameterInfo(int32_t paramID) {
    static const ParameterInfo empty = {"", "", 0.0f, 0.0f, 0.0f, 0, false};
    if (paramID < 0 || paramID >= kNumParameters) return empty;
    return parameterInfos[paramID];
}

// C interface implementation
static ParameterSync gParameterSync;

extern "C" {

void parameter_sync_init(void* rustParameterInterface) {
    gParameterSync.initialize(rustParameterInterface);
}

float parameter_sync_get_value(int32_t paramID) {
    return gParameterSync.getParameterValue(paramID);
}

void parameter_sync_set_value(int32_t paramID, float normalizedValue) {
    gParameterSync.updateParameterFromHost(paramID, normalizedValue);
}

void parameter_sync_process_updates() {
    gParameterSync.processUpdates();
}

const char* parameter_sync_get_name(int32_t paramID) {
    return gParameterSync.getParameterInfo(paramID).name;
}

const char* parameter_sync_get_unit(int32_t paramID) {
    return gParameterSync.getParameterInfo(paramID).unit;
}

float parameter_sync_get_min(int32_t paramID) {
    return gParameterSync.getParameterInfo(paramID).minValue;
}

float parameter_sync_get_max(int32_t paramID) {
    return gParameterSync.getParameterInfo(paramID).maxValue;
}

float parameter_sync_get_default(int32_t paramID) {
    return gParameterSync.getParameterInfo(paramID).defaultValue;
}

int32_t parameter_sync_get_step_count(int32_t paramID) {
    return gParameterSync.getParameterInfo(paramID).stepCount;
}

bool parameter_sync_is_automatable(int32_t paramID) {
    return gParameterSync.getParameterInfo(paramID).automatable;
}

} // extern "C"

} // namespace PeriodicInstruments