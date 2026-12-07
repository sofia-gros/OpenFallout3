//! Shared seam infrastructure (VV-101 style): external engine calls are
//! recorded in order in a log; results of external getters are supplied by
//! the caller as seam inputs, never fabricated inside the port.

pub type Log = Vec<String>;

pub fn note(log: &mut Log, s: String) {
    log.push(s);
}

/// A tile property write (trait id, float value, update flag), recorded.
pub fn set_trait(log: &mut Log, who: &str, trait_id: i64, value: f32, update: bool) {
    note(log, format!("{who}.set_trait({trait_id},{value},{update})"));
}
