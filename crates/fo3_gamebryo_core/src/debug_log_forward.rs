//! Printf-style debug log forwarder guarded by a global sink.
//!
//! Original behaviour (verified against the binary): a global log object
//! pointer is loaded and tested. When it is null the call does nothing.
//! When it is set, the format string and the caller's argument list are
//! forwarded unchanged to the sink's write method, exactly once. The C
//! variadic list is modelled here as an ordered slice of arguments.

/// One forwarded argument, in original order.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum LogArg {
    U32(u32),
    I32(i32),
    F64(f64),
    Ptr(usize),
}

/// The global log sink interface: only the single write method used by
/// the forwarder is modelled here.
pub trait LogSink {
    /// Receive a format string and its argument list, unchanged.
    fn write_formatted(&self, format: &str, args: &[LogArg]);
}

/// Forward one log message to the global sink when one is installed;
/// otherwise do nothing.
pub fn debug_log(sink: Option<&dyn LogSink>, format: &str, args: &[LogArg]) {
    if let Some(sink) = sink {
        sink.write_formatted(format, args);
    }
}
