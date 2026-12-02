/// Element registry — O(1) static lookup for all 94 elements
///
/// Zero allocations, no Arc/Mutex, pure static data.
/// Registry built at compile time via `const fn build_registry()`.
use crate::elements::data::build_registry;
use crate::elements::spec::ElementSpec;

/// Static registry array — index 0 unused (atomic numbers are 1-based)
static REGISTRY: [Option<&'static ElementSpec>; 95] = build_registry();

/// Element registry providing O(1) access to element specifications
pub struct ElementRegistry;

impl ElementRegistry {
    /// Get element specification by atomic number (1–94)
    ///
    /// Returns `None` for invalid atomic numbers (0 or >94).
    /// O(1) array lookup.
    pub fn get(z: u8) -> Option<&'static ElementSpec> {
        if z == 0 || z > 94 {
            return None;
        }
        REGISTRY[z as usize]
    }

    /// Iterate over all 94 element specifications in atomic number order
    pub fn all() -> impl Iterator<Item = &'static ElementSpec> {
        REGISTRY.iter().filter_map(|e| *e)
    }

    /// Find element by chemical symbol (case-sensitive, e.g., "H", "He", "Pu")
    ///
    /// O(94) linear search — acceptable for 94 elements.
    pub fn by_symbol(sym: &str) -> Option<&'static ElementSpec> {
        Self::all().find(|e| e.symbol == sym)
    }

    /// Total number of elements in the registry (always 94)
    pub fn count() -> usize {
        94
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_get_valid() {
        let h = ElementRegistry::get(1).unwrap();
        assert_eq!(h.symbol, "H");
        assert_eq!(h.name, "Hydrogen");
        assert_eq!(h.atomic_number, 1);

        let pu = ElementRegistry::get(94).unwrap();
        assert_eq!(pu.symbol, "Pu");
        assert_eq!(pu.name, "Plutonium");
        assert_eq!(pu.atomic_number, 94);
    }

    #[test]
    fn test_get_invalid() {
        assert!(ElementRegistry::get(0).is_none());
        assert!(ElementRegistry::get(95).is_none());
        assert!(ElementRegistry::get(255).is_none());
    }

    #[test]
    fn test_all_iterates_94() {
        let count = ElementRegistry::all().count();
        assert_eq!(count, 94);
    }

    #[test]
    fn test_all_in_order() {
        let elements: Vec<_> = ElementRegistry::all().collect();
        for (i, elem) in elements.iter().enumerate() {
            assert_eq!(elem.atomic_number, (i + 1) as u8);
        }
    }

    #[test]
    fn test_by_symbol() {
        let h = ElementRegistry::by_symbol("H").unwrap();
        assert_eq!(h.atomic_number, 1);

        let he = ElementRegistry::by_symbol("He").unwrap();
        assert_eq!(he.atomic_number, 2);

        let pu = ElementRegistry::by_symbol("Pu").unwrap();
        assert_eq!(pu.atomic_number, 94);

        // Case sensitive
        assert!(ElementRegistry::by_symbol("h").is_none());
        assert!(ElementRegistry::by_symbol("HE").is_none());
        assert!(ElementRegistry::by_symbol("Xx").is_none());
    }

    #[test]
    fn test_count() {
        assert_eq!(ElementRegistry::count(), 94);
    }

    #[test]
    fn test_hydrogen_dual_mode() {
        let h = ElementRegistry::get(1).unwrap();
        assert!(h.dual_mode);
    }

    #[test]
    fn test_no_other_dual_mode() {
        for z in 2..=94 {
            let elem = ElementRegistry::get(z).unwrap();
            assert!(!elem.dual_mode, "Element Z={} has dual_mode=true", z);
        }
    }

    /// Compile-time verification that ElementRegistry is Send + Sync
    #[test]
    fn test_send_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<ElementRegistry>();
        assert_send_sync::<&'static ElementSpec>();
    }

    /// Concurrent read test — verify no data races under parallel access
    #[test]
    fn test_concurrent_read() {
        use std::thread;

        let mut handles = vec![];

        for _ in 0..16 {
            let handle = thread::spawn(move || {
                for _ in 0..1000 {
                    for z in 1..=94 {
                        let elem = ElementRegistry::get(z).unwrap();
                        // Access various fields to ensure no data races
                        let _ = elem.atomic_number;
                        let _ = elem.symbol;
                        let _ = elem.category;
                        let _ = elem.group;
                        let _ = elem.period;
                    }
                }
            });
            handles.push(handle);
        }

        for handle in handles {
            handle.join().expect("Thread panicked");
        }
    }
}
