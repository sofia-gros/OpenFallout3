//! Shared helpers for the WV-B07 draft models (canon block at 0x540000).

pub type Trace = Vec<String>;

pub fn ev(trace: &mut Trace, s: String) {
    trace.push(s);
}
