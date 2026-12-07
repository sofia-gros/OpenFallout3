//! VV-130 implementation crate: rows held by VV-128 (the 119 rows other
//! than the two crash-branch candidates, which are not touched here),
//! implemented only where the canon body element trace was read and
//! verified against the original canon file. Extraction / worker /
//! console output are received through seam closures; the in-body
//! condition order, iteration, assignment and call order, constants and
//! arithmetic types follow the canon text.
pub mod part01;
pub mod part02;
pub mod part03;
pub mod part04;
pub mod part05;
pub mod part06;
pub mod part07;
pub mod part08;
pub mod part09;
pub mod part10;
pub mod part11;
pub mod part12;
pub mod part13;
pub mod part14;
pub mod part15;
pub mod part16;
pub mod part17;
pub mod part18;
pub mod part19;
pub mod part20;
pub mod part21;
pub mod part22;
pub mod part23;
