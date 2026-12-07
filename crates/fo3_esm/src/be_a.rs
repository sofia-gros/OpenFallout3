//! Shared seam log for the cparent draft modules (placement unit:
//! only the Log type from the cparent be_a module is landed here,
//! together with rest.rs; be_a's function drafts belong to another
//! canon file and are not part of this landing).

#[derive(Default, Debug, PartialEq)]
pub struct Log(pub Vec<String>);
impl Log {
    pub fn rec(&mut self, s: &str) { self.0.push(s.to_string()); }
}
