//! p09: split from m09 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x00460090: special idle free ----

/// Controller sequence stub.
pub struct SeqA {
    /// Identity token.
    pub id: usize,
    /// Name (used by the log seam).
    pub name: String,
    /// State.
    pub state: i32,
}

/// Idle stub: section plus sequence.
pub struct IdleA {
    /// Section.
    pub section: i32,
    /// Sequence.
    pub sequence: Option<Rc<SeqA>>,
}

/// Animation with input/state/output idle slots and 8 section tiles.
pub struct Animation {
    /// Section tiles (sequence ids by identity).
    pub tiles: [Option<Rc<SeqA>>; 8],
    /// Input idle.
    pub input: Option<Rc<IdleA>>,
    /// State idle.
    pub state_value: Option<Rc<IdleA>>,
    /// Output idles.
    pub output: [Option<Rc<IdleA>>; 2],
    /// Recorded blend-out seam calls: (section, immediate).
    pub blend_log: Vec<(i32, bool)>,
    /// Recorded manager assign seam calls (idle sections).
    pub manager_log: Vec<i32>,
    /// Recorded log seam lines.
    pub log_lines: Vec<String>,
}

impl Animation {
    /// Empty animation.
    pub fn new() -> Self {
        Self {
            tiles: [None, None, None, None, None, None, None, None],
            input: None,
            state_value: None,
            output: [None, None],
            blend_log: Vec::new(),
            manager_log: Vec::new(),
            log_lines: Vec::new(),
        }
    }

    /// One slot's free logic. Returns true when the caller must return
    /// (the just-started log path). Note the canon asymmetry: the input
    /// slot blends out with the idle's original section, the state slot
    /// with the remapped section.
    fn free_one(&mut self, which: u8, force_delete: bool) -> bool {
        let idle = match which {
            0 => self.input.clone(),
            _ => self.state_value.clone(),
        };
        let idle = match idle {
            Some(i) => i,
            None => return false,
        };
        let mut esection = idle.section;
        match esection {
            0x15 => esection = 4,
            0x14 => esection = 1,
            _ => {}
        }
        if let Some(seq) = &idle.sequence {
            let tile_match = self
                .tiles
                .get(esection as usize)
                .map(|t| t.as_ref().map(|s| s.id) == Some(seq.id))
                .unwrap_or(false);
            if tile_match {
                if force_delete {
                    self.tiles[esection as usize] = None;
                } else {
                    match seq.state {
                        2 | 5 => {
                            self.log_lines.push(seq.name.clone());
                            return true;
                        }
                        _ => {}
                    }
                    let blend_section = if which == 0 { idle.section } else { esection };
                    self.blend_log.push((blend_section, false));
                }
            }
        }
        let slot_full = self.output[0].is_some() && self.output[1].is_some();
        if !force_delete && self.output[0].is_none() {
            let v = if which == 0 { self.input.take() } else { self.state_value.take() };
            self.output[0] = v;
        } else if !force_delete && self.output[1].is_none() {
            let v = if which == 0 { self.input.take() } else { self.state_value.take() };
            self.output[1] = v;
        } else {
            let _ = slot_full;
            self.manager_log.push(idle.section);
            if which == 0 {
                self.input = None;
            } else {
                self.state_value = None;
            }
        }
        false
    }

    /// 0x00460090: free the input idle (section remapped 0x15 -> 4,
    /// 0x14 -> 1 for the tile index): when its sequence is the tile
    /// sequence, force-delete clears the tile; otherwise states 2/5 log
    /// (seam) and return, else blend out (original section). The idle
    /// then moves to a free output slot (unless forcing), or goes to
    /// the manager assign seam. When `free_queued` and a state idle
    /// exists, the same runs for it (blend out with the remapped
    /// section); otherwise the state idle is assigned into the input
    /// slot and the state slot cleared.
    pub fn free_special(&mut self, free_queued: bool, force_delete: bool) {
        if self.input.is_some() {
            if self.free_one(0, force_delete) {
                return;
            }
        }
        if free_queued && self.state_value.is_some() {
            if self.free_one(1, force_delete) {
                return;
            }
        } else {
            self.input = self.state_value.take();
        }
    }
}

impl Default for Animation {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x00470fd0: big object init ----

/// The big object: 173 i32 words (0x2b4 bytes); field +0x2b0 is word 172.
pub struct BigObj {
    /// Raw words.
    pub words: [i32; 173],
}

impl BigObj {
    /// 0x00470fd0: zero the whole object, zero the inner block again,
    /// store `a` at +0x2b0, and when `b` is nonzero run the part init
    /// seam with it. Returns self.
    pub fn init(&mut self, a: i32, b: i32, init_part: &mut dyn FnMut(i32)) -> &mut Self {
        self.words = [0; 173];
        // The inner block (words 91..171) is zeroed a second time in canon.
        for w in self.words[91..171].iter_mut() {
            *w = 0;
        }
        self.words[172] = a;
        if b != 0 {
            init_part(b);
        }
        self
    }
}

// ---- 0x0046ab00: list processing ----

/// Manager global state (globals are seam inputs/outputs).
pub struct GlobalsL {
    /// Debug log flag.
    pub debug: bool,
    /// Mode flags byte.
    pub flags: u8,
    /// Global counter (incremented for flagged entries).
    pub counter: i32,
    /// Global alpha float.
    pub alpha: f32,
    /// Recorded critical section events.
    pub crit_log: Vec<&'static str>,
    /// Recorded log seam lines.
    pub log_lines: Vec<String>,
}

/// List object.
pub struct ListObj {
    /// Identity token.
    pub id: usize,
    /// Flag byte at +0x1a.
    pub flag_1a: u8,
    /// Field at +0x1c.
    pub flag_1c: i32,
    /// Counter at +0x24 (unsigned, compared > 0).
    pub counter_24: u32,
    /// Flag byte at +0x18.
    pub flag_18: u8,
    /// Flag byte at +0x19.
    pub flag_19: u8,
    /// Flag byte at +0x2d.
    pub flag_2d: bool,
    /// Extra name (extra record seam field).
    pub extra_name: Option<String>,
    /// Check seam result.
    pub check: bool,
    /// Recorded update seam calls (the +0x8c virtual).
    pub update_count: u32,
    /// Recorded apply seam calls.
    pub apply_count: u32,
    /// Recorded color seam calls: (color, mode).
    pub color_log: Vec<([f32; 4], i32)>,
}

/// List manager.
pub struct ManagerL {
    /// Items in list order.
    pub items: Vec<Rc<RefCell<ListObj>>>,
    /// Item count (the gate and removal bookkeeping).
    pub count: u32,
    /// Recorded removal seam kinds: "head" / "tail" / "middle".
    pub removed_log: Vec<&'static str>,
}

impl ManagerL {
    fn remove_at(&mut self, idx: usize) {
        if idx == 0 {
            self.removed_log.push("head");
            self.items.remove(0);
        } else if idx + 1 == self.items.len() {
            self.removed_log.push("tail");
            self.items.pop();
        } else {
            self.removed_log.push("middle");
            self.items.remove(idx);
        }
        self.count -= 1;
    }

    /// 0x0046ab00: an empty list returns before the critical section.
    /// Under the section (recorded): walk the list with a saved cursor
    /// (get-next advances before processing). Per object: flag 0x1a
    /// runs the register seam and clears; field 0x1c set runs the check
    /// seam — passing with counter 0x24 > 0 logs (debug, seam) and
    /// updates (seam), passing with zero counter logs and sets flag
    /// 0x18; field 0x1c clear updates directly. Flag 0x19 with flag
    /// 0x18 clear applies (seam). Flag 0x18 set: flagged entries bump
    /// the global counter, log, and color green (mode flags 1/2);
    /// unflagged entries under mode bit 0x10 color red; then the
    /// element is removed at the saved cursor. Leave the section.
    pub fn process_list(&mut self, globals: &mut GlobalsL, register: &mut dyn FnMut(usize)) {
        if self.count == 0 {
            return;
        }
        globals.crit_log.push("enter");
        let mut pos = 0usize;
        while pos < self.items.len() {
            let cur = pos;
            let obj = self.items[pos].clone();
            pos += 1;
            {
                let mut o = obj.borrow_mut();
                if o.flag_1a != 0 {
                    register(o.id);
                    o.flag_1a = 0;
                }
                if o.flag_1c != 0 {
                    if o.check {
                        if o.counter_24 > 0 {
                            if globals.debug {
                                globals.log_lines.push(format!("a:{}", o.extra_name.clone().unwrap_or_default()));
                            }
                            o.update_count += 1;
                        } else {
                            if globals.debug {
                                globals.log_lines.push(format!("b:{}", o.extra_name.clone().unwrap_or_default()));
                            }
                            o.flag_18 = 1;
                        }
                    }
                } else {
                    o.update_count += 1;
                }
                if o.flag_19 != 0 && o.flag_18 == 0 {
                    o.apply_count += 1;
                }
                if o.flag_18 != 0 {
                    if o.flag_2d {
                        globals.counter += 1;
                        if globals.debug {
                            globals.log_lines.push(format!("c:{}:{}", globals.counter, o.extra_name.clone().unwrap_or_default()));
                        }
                        if globals.flags & 1 != 0 {
                            o.color_log.push(([0.0, 1.0, 0.0, 1.0], 1));
                        }
                        if globals.flags & 2 != 0 {
                            o.color_log.push(([0.0, 1.0, 0.0, globals.alpha], 0));
                        }
                    } else if globals.flags & 0x10 != 0 {
                        if globals.flags & 1 != 0 {
                            o.color_log.push(([1.0, 0.0, 0.0, 1.0], 1));
                        }
                        if globals.flags & 2 != 0 {
                            o.color_log.push(([1.0, 0.0, 0.0, globals.alpha], 0));
                        }
                    }
                    drop(o);
                    self.remove_at(cur);
                    pos -= 1;
                }
            }
        }
        globals.crit_log.push("leave");
    }
}
