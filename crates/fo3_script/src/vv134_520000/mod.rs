//! VV-134 implementation crate: the two rows confirmed by RA-139
//! (0x0052db10 / 0x0052dc00). All canon elements are implemented as-is;
//! only the null-form / null-quest else branch — which in the canon
//! dereferences the null form itself and crashes before printing — is
//! replaced with a safe placeholder report, per the RA-139 ruling.
//! Extraction / objective lookup / error output are received through
//! seam closures; the in-body condition order, assignment and call
//! order, constants and arithmetic types follow the canon text and
//! were re-verified against the binary disassembly.
pub mod part01;
