//! The two bare singleton-address getters: each body is
//! exactly the return of the one global instance's
//! address, with no other computation. The port keeps
//! each instance in a static and returns its reference.

use std::sync::OnceLock;

/// The global random source: the generator object whose
/// address the first getter returns. Its fields are read
/// only through its own rows, not by the getter.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct GlobalRandomSource {
    /// The generator's state word.
    pub state: u32,
}

/// Return the global random source instance.
pub fn random_source() -> &'static GlobalRandomSource {
    static INSTANCE: OnceLock<GlobalRandomSource> = OnceLock::new();
    INSTANCE.get_or_init(GlobalRandomSource::default)
}

/// The global manager singleton whose address the second
/// getter returns: callers read its first field as a
/// presence flag and call its add row through it.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct ManagerSingleton {
    /// The first field, read as a presence flag.
    pub first_field: u32,
}

/// Return the global manager singleton instance.
pub fn manager_singleton() -> &'static ManagerSingleton {
    static INSTANCE: OnceLock<ManagerSingleton> = OnceLock::new();
    INSTANCE.get_or_init(ManagerSingleton::default)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn getters_return_the_same_instance() {
        assert!(std::ptr::eq(random_source(), random_source()));
        assert!(std::ptr::eq(manager_singleton(), manager_singleton()));
    }
}
