//! Getter that forwards through a held sub-object.
//!
//! Original behaviour (verified against the binary): the owner holds a
//! sub-object pointer at offset +0x60. If it is null the getter returns 0
//! without any call. Otherwise it tail-calls the sub-object's virtual
//! slot at +0x278 and returns that call's result unchanged. Callers use
//! the result as an object pointer (truthiness checks and field reads).

/// The sub-object interface: only the single virtual slot used by the
/// forwarding getter is modelled here.
pub trait ForwardTarget {
    /// Invoke virtual slot +0x278 on the sub-object.
    fn invoke_slot_278(&self) -> usize;
}

/// Owner holding the optional sub-object at offset +0x60.
pub struct ForwardOwner<'a> {
    pub member: Option<&'a dyn ForwardTarget>,
}

impl ForwardOwner<'_> {
    /// Return 0 when no sub-object is held; otherwise return the result
    /// of the sub-object's slot +0x278 call, unchanged.
    pub fn forwarded_value(&self) -> usize {
        match self.member {
            Some(member) => member.invoke_slot_278(),
            None => 0,
        }
    }
}
