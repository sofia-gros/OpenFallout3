//! VV-128 implementation crate: rows held by VV-127, implemented only where
//! the canon body element trace was read and verified against the original
//! canon file. Extraction / worker / console output are received through
//! seam closures; the in-body condition order, iteration, assignment and
//! call order, constants and arithmetic types follow the canon text.
pub mod part01;
pub mod part02;
