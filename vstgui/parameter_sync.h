//
// Parameter Sync - Bridge between VSTGUI editor and Rust parameter system
//

#pragma once

#include "vstgui_compat.h"

#include <cframe.h>
#include <controls/ccontrol.h>
#include <controls/icontrollistener.h>

#include <array>
#include <atomic>
#include <mutex>
#include <queue>
#include <functional>

namespace PeriodicInstruments {

// Parameter IDs (must match Rust side - PeriodicInstrumentsParams)
enum ParameterID : int32_t {
    kParamMasterGain      = 0,
    kParamElementSelector = 1,
    kParamMass            = 2,
    kParamReactivity      = 3,
    kParamState           = 4,
    kParamRadiance        = 5,
    kNumParameters        = 6
};

// Thread-safe parameter queue for UI ↔ Audio thread communication
class ParameterQueue {
public:
    struct ParameterChange {
        int32_t paramID;
        float normalizedValue;
        bool beginEdit;
        bool endEdit;
    };
    
    // Push from audio thread (lock-free friendly)
    void pushFromAudio(int32_t paramID, float normalizedValue) {
        ParameterChange change{paramID, normalizedValue, false, false};
        std::lock_guard<std::mutex> lock(mutex);
        queue.push(change);
    }
    
    // Push from UI thread
    void pushFromUI(int32_t paramID, float normalizedValue, bool beginEdit, bool endEdit) {
        ParameterChange change{paramID, normalizedValue, beginEdit, endEdit};
        std::lock_guard<std::mutex> lock(mutex);
        queue.push(change);
    }
    
    // Pop from UI thread (process parameter changes from audio)
    bool popFromAudio(ParameterChange& change) {
        std::lock_guard<std::mutex> lock(mutex);
        if (queue.empty()) return false;
        change = queue.front();
        queue.pop();
        return true;
    }
    
    // Pop from audio thread (process parameter changes from UI)
    bool popFromUI(ParameterChange& change) {
        std::lock_guard<std::mutex> lock(mutex);
        if (queue.empty()) return false;
        change = queue.front();
        queue.pop();
        return true;
    }
    
    // Check if queue has items
    bool hasAudioChanges() const {
        std::lock_guard<std::mutex> lock(mutex);
        return !queue.empty();
    }
    
    bool hasUIChanges() const {
        std::lock_guard<std::mutex> lock(mutex);
        return !queue.empty();
    }
    
private:
    // Using a simple lock-free queue (single producer, single consumer per direction)
    // In practice, would use crossbeam-channel or similar
    mutable std::mutex mutex;
    std::queue<ParameterChange> queue;
};

// Parameter synchronization manager
class ParameterSync {
public:
    ParameterSync();
    ~ParameterSync();
    
    // Initialize with Rust callbacks
    void initialize(void* rustParameterInterface);
    
    // Called from UI thread to send parameter change to host
    void sendParameterChange(int32_t paramID, float normalizedValue);
    void sendParameterBeginEdit(int32_t paramID);
    void sendParameterEndEdit(int32_t paramID);
    
    // Called from audio thread (via Rust) to update UI
    void updateParameterFromHost(int32_t paramID, float normalizedValue);
    
    // Process pending parameter updates (call from UI thread periodically)
    void processUpdates();
    
    // Get current parameter value
    float getParameterValue(int32_t paramID) const;
    
    // Set all parameter values at once (initial sync)
    void setAllParameterValues(const std::array<float, kNumParameters>& values);
    
    // Parameter info for host
    struct ParameterInfo {
        const char* name;
        const char* unit;
        float minValue;
        float maxValue;
        float defaultValue;
        int32_t stepCount;  // 0 = continuous, >0 = discrete steps
        bool automatable;
    };
    
    static const ParameterInfo& getParameterInfo(int32_t paramID);
    
private:
    // Parameter values (accessed from both threads - use atomics)
    std::array<std::atomic<float>, kNumParameters> parameterValues;
    
    // Pending updates from host (audio thread -> UI thread)
    ParameterQueue hostToUIQueue;
    
    // Pending updates from UI (UI thread -> audio thread)
    ParameterQueue uiToHostQueue;
    
    // Rust callback interface (set during initialization)
    void* rustInterface = nullptr;
    
    // Update processing
    void processHostToUIUpdates();
    void processUIToHostUpdates();
};

// C interface for Rust FFI
extern "C" {
    // Initialize parameter sync with Rust parameter interface
    void parameter_sync_init(void* rustParameterInterface);
    
    // Get parameter value (called from Rust)
    float parameter_sync_get_value(int32_t paramID);
    
    // Set parameter value from host (called from Rust)
    void parameter_sync_set_value(int32_t paramID, float normalizedValue);
    
    // Process pending updates (called from UI thread)
    void parameter_sync_process_updates();
    
    // Get parameter info (called from Rust during plugin initialization)
    const char* parameter_sync_get_name(int32_t paramID);
    const char* parameter_sync_get_unit(int32_t paramID);
    float parameter_sync_get_min(int32_t paramID);
    float parameter_sync_get_max(int32_t paramID);
    float parameter_sync_get_default(int32_t paramID);
    int32_t parameter_sync_get_step_count(int32_t paramID);
    bool parameter_sync_is_automatable(int32_t paramID);
}

} // namespace PeriodicInstruments