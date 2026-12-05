//
// Parameter Sync Implementation
//

#include "parameter_sync.h"
#include "editor.h"
#include <algorithm>

namespace PeriodicInstruments {

// Static instance
static ParameterSync* gParameterSync = nullptr;

// Parameter info array (must match Rust side)
static const ParameterSync::ParameterInfo parameterInfos[kNumParameters] = {
    {
        "Element Selector",
        "",
        0.0f,
        1.0f,
        0.0f,
        94,  // 94 discrete steps (elements 1-94)
        true
    },
    {
        "Master Gain",
        "dB",
        0.0f,
        1.0f,
        0.5f,
        0,  // Continuous
        true
    },
    {
        "Mass",
        "",
        0.0f,
        1.0f,
        0.5f,
        0,  // Continuous
        true
    },
    {
        "Reactivity",
        "",
        0.0f,
        1.0f,
        0.5f,
        0,  // Continuous
        true
    },
    {
        "State",
        "",
        0.0f,
        1.0f,
        0.5f,
        0,  // Continuous
        true
    },
    {
        "Radiance",
        "",
        0.0f,
        1.0f,
        0.5f,
        0,  // Continuous
        true
    }
};

ParameterSync::ParameterSync() {
    // Initialize all parameters to default values
    parameterValues[kParamElementSelector].store(0.0f, std::memory_order_relaxed);
    parameterValues[kParamMasterGain].store(0.5f, std::memory_order_relaxed);
    parameterValues[kParamMass].store(0.5f, std::memory_order_relaxed);
    parameterValues[kParamReactivity].store(0.5f, std::memory_order_relaxed);
    parameterValues[kParamState].store(0.5f, std::memory_order_relaxed);
    parameterValues[kParamRadiance].store(0.5f, std::memory_order_relaxed);
}

ParameterSync::~ParameterSync() = default;

void ParameterSync::initialize(void* rustParameterInterface) {
    rustInterface = rustParameterInterface;
}

void ParameterSync::sendParameterChange(int32_t paramID, float normalizedValue) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    
    // Update local value immediately for UI responsiveness
    parameterValues[paramID].store(normalizedValue, std::memory_order_relaxed);
    
    // Queue for host
    uiToHostQueue.pushFromUI(paramID, normalizedValue, false, false);
}

void ParameterSync::sendParameterBeginEdit(int32_t paramID) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    uiToHostQueue.pushFromUI(paramID, parameterValues[paramID].load(std::memory_order_relaxed), true, false);
}

void ParameterSync::sendParameterEndEdit(int32_t paramID) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    uiToHostQueue.pushFromUI(paramID, parameterValues[paramID].load(std::memory_order_relaxed), false, true);
}

void ParameterSync::updateParameterFromHost(int32_t paramID, float normalizedValue) {
    if (paramID < 0 || paramID >= kNumParameters) return;
    
    // Queue for UI thread
    hostToUIQueue.pushFromAudio(paramID, normalizedValue);
}

void ParameterSync::processUpdates() {
    processHostToUIUpdates();
    processUIToHostUpdates();
}

void ParameterSync::processHostToUIUpdates() {
    ParameterQueue::ParameterChange change;
    while (hostToUIQueue.popFromAudio(change)) {
        // Update local value
        parameterValues[change.paramID].store(change.normalizedValue, std::memory_order_relaxed);
        
        // Notify UI (editor will pick this up via its own update mechanism)
        // The editor polls parameter values or we could use a callback
    }
}

void ParameterSync::processUIToHostUpdates() {
    ParameterQueue::ParameterChange change;
    while (uiToHostQueue.popFromUI(change)) {
        // Send to Rust/host
        if (rustInterface) {
            // This would call into Rust via FFI
            // For now, the editor handles this directly via IRustCallbacks
        }
    }
}

float ParameterSync::getParameterValue(int32_t paramID) const {
    if (paramID < 0 || paramID >= kNumParameters) return 0.0f;
    return parameterValues[paramID].load(std::memory_order_relaxed);
}

void ParameterSync::setAllParameterValues(const std::array<float, kNumParameters>& values) {
    for (int i = 0; i < kNumParameters; ++i) {
        parameterValues[i].store(values[i], std::memory_order_relaxed);
    }
}

const ParameterSync::ParameterInfo& ParameterSync::getParameterInfo(int32_t paramID) {
    static const ParameterSync::ParameterInfo defaultInfo = {"Unknown", "", 0.0f, 1.0f, 0.0f, 0, false};
    if (paramID >= 0 && paramID < kNumParameters) {
        return parameterInfos[paramID];
    }
    return defaultInfo;
}

// C interface implementation
extern "C" {

void parameter_sync_init(void* rustParameterInterface) {
    if (!gParameterSync) {
        gParameterSync = new ParameterSync();
    }
    gParameterSync->initialize(rustParameterInterface);
}

float parameter_sync_get_value(int32_t paramID) {
    if (gParameterSync) {
        return gParameterSync->getParameterValue(paramID);
    }
    return 0.0f;
}

void parameter_sync_set_value(int32_t paramID, float normalizedValue) {
    if (gParameterSync) {
        gParameterSync->updateParameterFromHost(paramID, normalizedValue);
    }
}

void parameter_sync_process_updates() {
    if (gParameterSync) {
        gParameterSync->processUpdates();
    }
}

const char* parameter_sync_get_name(int32_t paramID) {
    return ParameterSync::getParameterInfo(paramID).name;
}

const char* parameter_sync_get_unit(int32_t paramID) {
    return ParameterSync::getParameterInfo(paramID).unit;
}

float parameter_sync_get_min(int32_t paramID) {
    return ParameterSync::getParameterInfo(paramID).minValue;
}

float parameter_sync_get_max(int32_t paramID) {
    return ParameterSync::getParameterInfo(paramID).maxValue;
}

float parameter_sync_get_default(int32_t paramID) {
    return ParameterSync::getParameterInfo(paramID).defaultValue;
}

int32_t parameter_sync_get_step_count(int32_t paramID) {
    return ParameterSync::getParameterInfo(paramID).stepCount;
}

bool parameter_sync_is_automatable(int32_t paramID) {
    return ParameterSync::getParameterInfo(paramID).automatable;
}

} // extern "C"

} // namespace PeriodicInstruments