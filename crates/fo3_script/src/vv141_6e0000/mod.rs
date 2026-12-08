//! VV-138 implementation crate: the 86 rows classified no-draft by the
//! VV-136 audit of the 006e0000 canon file, implemented only where the
//! canon body element trace was read and verified. External calls,
//! virtual calls and global accesses are received through seam closures
//! or explicit state parameters; the in-body condition order, iteration,
//! assignment and call order, constants and arithmetic types follow the
//! canon text. One row (the preference-path initialiser) is held: see
//! the implementation notes.
pub mod part01;
pub mod part02;
pub mod part03;
pub mod part04;
