//! Mora Rust Android Core.
pub mod core_api;
pub mod event_logger;
pub mod identity;
pub mod jni_bridge;
pub mod network_monitor;
pub mod profile_store;
pub mod profiles;
pub mod runtime_manager;
pub mod security;
pub mod security_auditor;
pub mod system_config;

/// Capability flag: checked 32-bit integer arithmetic helpers.
pub const CAP_INTEGER_ARITHMETIC: u32 = 1;
/// Capability flag: profile label normalization and validation.
pub const CAP_PROFILE_LABELS: u32 = 2;
/// Capability flag: profile ID validation.
pub const CAP_PROFILE_IDS: u32 = 4;
/// Capability flag: safe-text validation.
pub const CAP_SAFE_TEXT: u32 = 8;
/// Capability flag: the profile store module.
pub const CAP_PROFILE_STORE: u32 = 16;
/// Capability flag: the system config module.
pub const CAP_SYSTEM_CONFIG: u32 = 32;
/// Capability flag: the runtime manager module.
pub const CAP_RUNTIME_MANAGER: u32 = 64;
/// Capability flag: the event logger module.
pub const CAP_EVENT_LOGGER: u32 = 128;
/// Capability flag: the network monitor module.
pub const CAP_NETWORK_MONITOR: u32 = 256;
/// Capability flag: the security auditor module.
pub const CAP_SECURITY_AUDITOR: u32 = 512;
/// Capability flag: the unified versioned JSON dispatcher (`core_api`).
pub const CAP_UNIFIED_CORE_API: u32 = 1024;
/// Version of the public core contract exposed to JNI/C callers.
pub const CORE_API_VERSION: u32 = 9;
/// Bitmask of every capability this build provides (all `CAP_*` flags).
pub const CORE_CAPABILITIES: u32 = CAP_INTEGER_ARITHMETIC
    | CAP_PROFILE_LABELS
    | CAP_PROFILE_IDS
    | CAP_SAFE_TEXT
    | CAP_PROFILE_STORE
    | CAP_SYSTEM_CONFIG
    | CAP_RUNTIME_MANAGER
    | CAP_EVENT_LOGGER
    | CAP_NETWORK_MONITOR
    | CAP_SECURITY_AUDITOR
    | CAP_UNIFIED_CORE_API;

/// Returns the public core API version ([`CORE_API_VERSION`]).
#[no_mangle]
pub extern "C" fn mora_core_api_version() -> u32 {
    CORE_API_VERSION
}

/// Returns the capability bitmask ([`CORE_CAPABILITIES`]) for feature negotiation.
#[no_mangle]
pub extern "C" fn mora_core_capabilities() -> u32 {
    CORE_CAPABILITIES
}

/// Adds two `i32` values with wrapping overflow semantics.
#[no_mangle]
pub extern "C" fn mora_add_i32(left: i32, right: i32) -> i32 {
    left.wrapping_add(right)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn version_nine() {
        assert_eq!(mora_core_api_version(), 9);
    }

    #[test]
    fn capabilities_cover_all_flags() {
        assert_eq!(
            mora_core_capabilities(),
            CAP_INTEGER_ARITHMETIC
                | CAP_PROFILE_LABELS
                | CAP_PROFILE_IDS
                | CAP_SAFE_TEXT
                | CAP_PROFILE_STORE
                | CAP_SYSTEM_CONFIG
                | CAP_RUNTIME_MANAGER
                | CAP_EVENT_LOGGER
                | CAP_NETWORK_MONITOR
                | CAP_SECURITY_AUDITOR
                | CAP_UNIFIED_CORE_API
        );
    }

    #[test]
    fn adds() {
        assert_eq!(mora_add_i32(20, 22), 42);
    }

    #[test]
    fn wraps() {
        assert_eq!(mora_add_i32(i32::MAX, 1), i32::MIN);
    }
}
