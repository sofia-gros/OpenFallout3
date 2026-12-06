//! Miscellaneous held bodies drafted from their canon bodies.
/// Empty body: do nothing and return.
pub fn held_noop() {}
/// Empty body: do nothing and return.
pub fn held_noop_1() {}
/// Empty body: do nothing and return.
pub fn held_noop_2() {}
/// Empty body: do nothing and return.
pub fn held_noop_3() {}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn held_noop_runs() { held_noop(); }
    #[test]
    fn held_noop_1_runs() { held_noop_1(); }
    #[test]
    fn held_noop_2_runs() { held_noop_2(); }
    #[test]
    fn held_noop_3_runs() { held_noop_3(); }
}
