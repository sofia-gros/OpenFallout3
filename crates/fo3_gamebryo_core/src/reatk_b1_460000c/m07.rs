//! m07: 0x00474c70, 0x0047e210, 0x00471ef0, 0x00471ca0.
//! Unidentified callees/constants are named seams; no invented values.

use std::cell::RefCell;
use std::rc::Rc;

// ---- shared TLS tag context ----

/// TLS allocation-tag stub: current value plus set/restore record.
pub struct TlsCtx {
    /// Current tag.
    pub current: i32,
    /// Recorded values: set tag at guard entry, restored tag at exit.
    pub log: Vec<i32>,
}

impl TlsCtx {
    /// New context (tag 0).
    pub fn new() -> Self {
        Self { current: 0, log: Vec::new() }
    }
    /// Guard entry: set the tag, return the saved one.
    pub fn set(&mut self, tag: i32) -> i32 {
        let saved = self.current;
        self.current = tag;
        self.log.push(tag);
        saved
    }
    /// Guard exit: restore the saved tag.
    pub fn restore(&mut self, saved: i32) {
        self.current = saved;
        self.log.push(saved);
    }
}

// ---- 0x00474c70: clone registry ----

/// Reference-counted clone object.
pub struct RefObjC {
    /// Reference count.
    pub refs: i32,
    /// Whether the destroy seam fired.
    pub destroyed: bool,
}

fn incref(obj: &Rc<RefCell<RefObjC>>) {
    obj.borrow_mut().refs += 1;
}

fn decref(obj: &Rc<RefCell<RefObjC>>) {
    let mut o = obj.borrow_mut();
    o.refs -= 1;
    if o.refs == 0 {
        o.destroyed = true;
    }
}

/// Clone context (canon CopyInfo): bucket count 0x101, scale (1,1,1).
pub struct CopyInfo {
    /// Bucket count passed to init.
    pub buckets: u32,
    /// Scale triple, set to (1.0, 1.0, 1.0) by the constructor.
    pub scale: [f32; 3],
}

/// Chain link node (pool allocated, 8 bytes in canon).
pub struct LinkC {
    /// Held object (the displaced holder object).
    pub data: Option<Rc<RefCell<RefObjC>>>,
    /// Next link.
    pub next: Option<Box<LinkC>>,
}

/// Registry entry: key plus holder (current object and displaced chain).
pub struct EntryC {
    /// Form key token.
    pub key: usize,
    /// Current holder object.
    pub holder_obj: Option<Rc<RefCell<RefObjC>>>,
    /// Chain of displaced objects.
    pub chain: Option<Box<LinkC>>,
}

/// Manager: chain of entry slots (a trailing empty slot is the sentinel).
pub struct ManagerC {
    /// Slots in chain order.
    pub slots: Vec<Option<EntryC>>,
    /// Recorded insert-set seam calls (entry keys).
    pub set_log: Vec<usize>,
    /// TLS tag context (guard tag 0x31).
    pub tls: TlsCtx,
}

impl ManagerC {
    /// Empty manager.
    pub fn new() -> Self {
        Self { slots: Vec::new(), set_log: Vec::new(), tls: TlsCtx::new() }
    }

    /// 0x00474c70: a null form returns before the guard. Under the tag
    /// guard (0x31): search the chain for an entry with the form key
    /// (the trailing empty slot ends the search). When absent, allocate
    /// an entry (pool seam modeled by creation), store the key, and call
    /// the set seam. Then, `count` times: build a clone context, clone
    /// the form (seam), hold the clone in a smart pointer (incref); a
    /// present clone displaces the holder object into a fresh chain
    /// link (pool seam) when one is held, then replaces the holder when
    /// different (old decref, clone incref); an empty holder takes the
    /// clone (incref). The smart pointer releases at each iteration end.
    pub fn register(
        &mut self,
        form: Option<usize>,
        count: u32,
        clone_seam: &mut dyn FnMut(usize, &CopyInfo) -> Option<Rc<RefCell<RefObjC>>>,
        alloc_seam: &mut dyn FnMut() -> LinkC,
    ) {
        let form = match form {
            Some(f) => f,
            None => return,
        };
        let saved = self.tls.set(0x31);
        let mut found_idx: Option<usize> = None;
        for idx in 0..self.slots.len() {
            if found_idx.is_some() {
                break;
            }
            match &self.slots[idx] {
                None => {
                    if idx + 1 == self.slots.len() {
                        break;
                    }
                }
                Some(e) => {
                    if e.key == form {
                        found_idx = Some(idx);
                    }
                }
            }
        }
        let entry_idx = match found_idx {
            Some(i) => i,
            None => {
                self.slots.push(Some(EntryC { key: form, holder_obj: None, chain: None }));
                self.set_log.push(form);
                self.slots.len() - 1
            }
        };
        if count > 0 {
            let mut i = count;
            loop {
                let info = CopyInfo { buckets: 0x101, scale: [1.0, 1.0, 1.0] };
                let clone = clone_seam(form, &info);
                if let Some(clone) = &clone {
                    incref(clone);
                    let entry = self.slots[entry_idx].as_mut().unwrap();
                    if entry.holder_obj.is_some() {
                        let mut link = alloc_seam();
                        let old = entry.holder_obj.as_ref().unwrap().clone();
                        incref(&old);
                        link.data = Some(old);
                        link.next = entry.chain.take();
                        entry.chain = Some(Box::new(link));
                        let same = entry
                            .holder_obj
                            .as_ref()
                            .map(|o| Rc::ptr_eq(o, clone))
                            .unwrap_or(false);
                        if !same {
                            let old = entry.holder_obj.take().unwrap();
                            decref(&old);
                            entry.holder_obj = Some(clone.clone());
                            incref(clone);
                        }
                    } else {
                        entry.holder_obj = Some(clone.clone());
                        incref(clone);
                    }
                    decref(clone);
                }
                i -= 1;
                if i == 0 {
                    break;
                }
            }
        }
        self.tls.restore(saved);
    }
}

impl Default for ManagerC {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x0047e210: armor-with-extra scan ----

/// Extra list stub: check seam result plus recorded calls.
pub struct ExtraChk {
    /// Check seam result.
    pub check_result: bool,
    /// Recorded check seam calls (flag arguments).
    pub check_calls: Vec<i32>,
}

/// Container entry: extras chain plus form fields.
pub struct EntryE2 {
    /// Extras chain (a null item ends the inner scan).
    pub extras: Vec<Option<ExtraChk>>,
    /// Form type byte (0x18 gates the scan).
    pub form_type: u8,
    /// Form flags byte at +0x17a.
    pub form_flags: u8,
}

/// Container of entries (a null item ends the outer scan).
pub struct ContainerE2 {
    /// Entries in list order.
    pub entries: Vec<Option<EntryE2>>,
}

impl ContainerE2 {
    /// 0x0047e210: scan entries in order; for a type-0x18 form (and
    /// only until found), scan its extras: an extra whose check seam
    /// (flag 0) passes while form flag bit 0 is set marks found.
    pub fn any_flagged_armor(&mut self) -> bool {
        let mut found = false;
        for slot in self.entries.iter_mut() {
            let entry = match slot {
                Some(e) => e,
                None => break,
            };
            if entry.form_type == 0x18 && !found {
                for extra_slot in entry.extras.iter_mut() {
                    if found {
                        break;
                    }
                    let extra = match extra_slot {
                        Some(x) => x,
                        None => break,
                    };
                    extra.check_calls.push(0);
                    if extra.check_result && entry.form_flags & 1 != 0 {
                        found = true;
                    }
                }
            }
        }
        found
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::p07::*;
