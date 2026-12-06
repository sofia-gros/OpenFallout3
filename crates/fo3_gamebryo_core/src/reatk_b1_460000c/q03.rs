//! q03: split from p03 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x0047f4b0: flagged form processing under a lock ----

/// Form stub for the flagged processing pass.
pub struct FormF {
    /// Identity token.
    pub id: usize,
    /// Flags word; bit 3 is the tested flag.
    pub flags: u32,
    /// Type byte.
    pub type_id: u8,
    /// Evaluate seam result.
    pub eval: bool,
    /// Recorded evaluate seam calls.
    pub eval_calls: Vec<i32>,
}

/// Element: form source plus the compute seam.
pub struct ElemF {
    /// Form returned by the get-form seam.
    pub form: Option<Rc<RefCell<FormF>>>,
    /// Compute seam result.
    pub compute_result: i32,
    /// Recorded compute seam calls (param field token).
    pub compute_calls: Vec<i32>,
}

/// Element list node.
pub struct ENodeF {
    /// Element index.
    pub elem: Option<usize>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Item: element list plus the +0x08 context value.
pub struct ItemF {
    /// Element nodes.
    pub elems: Vec<ENodeF>,
    /// Element head index.
    pub head: Option<usize>,
    /// Context value at +0x08.
    pub field_08: i32,
}

/// Item list node.
pub struct ONodeF {
    /// Item index.
    pub item: Option<usize>,
    /// Next node index.
    pub next: Option<usize>,
}

/// Global state stub: fields plus recorded seam calls.
pub struct GlobF {
    /// Field at +0x3c.
    pub field_3c: i32,
    /// Triple at +0x2c.
    pub triple: [i32; 3],
    /// Recorded set-current seam calls (element tokens).
    pub set_current_log: Vec<usize>,
    /// Recorded set-context seam calls.
    pub set_context_log: Vec<i32>,
    /// Recorded sub reset seam calls.
    pub sub_reset_log: Vec<i32>,
    /// Recorded sub activate seam calls.
    pub sub_activate_log: Vec<i32>,
}

/// Recursive lock stub.
pub struct LockF {
    /// Owner token.
    pub owner: i32,
    /// Recursion count.
    pub count: i32,
    /// Recorded acquire seam calls.
    pub acquire_log: Vec<i32>,
}

impl LockF {
    /// Unlock: decrement the count; at zero, clear the owner.
    pub fn unlock(&mut self) {
        self.count -= 1;
        if self.count == 0 {
            self.owner = 0;
        }
    }
}

/// Parameter record.
pub struct ParamF4 {
    /// Triple at +0x2c.
    pub triple: [i32; 3],
    /// Field at +0x3c.
    pub field_3c: i32,
    /// Field at +0x38 (unused by the trace).
    pub field_38: i32,
}

/// Owner for the flagged processing pass.
pub struct OwnerF4 {
    /// Item nodes.
    pub nodes: Vec<ONodeF>,
    /// Head node index.
    pub head: Option<usize>,
    /// Items.
    pub items: Vec<ItemF>,
    /// Elements.
    pub elems: Vec<ElemF>,
    /// Restart flag at +0x10.
    pub restart_flag: bool,
    /// Global state.
    pub glob: GlobF,
    /// Lock.
    pub lock: LockF,
    /// Recorded TLS guard seam events (tag at entry, restore at exit).
    pub tls_log: Vec<i32>,
}

impl OwnerF4 {
    /// Empty owner.
    pub fn new() -> Self {
        Self {
            nodes: Vec::new(),
            head: None,
            items: Vec::new(),
            elems: Vec::new(),
            restart_flag: false,
            glob: GlobF { field_3c: 0, triple: [0; 3], set_current_log: Vec::new(), set_context_log: Vec::new(), sub_reset_log: Vec::new(), sub_activate_log: Vec::new() },
            lock: LockF { owner: 0, count: 0, acquire_log: Vec::new() },
            tls_log: Vec::new(),
        }
    }

    /// 0x0047f4b0: clear the restart flag; a null param or a zero param
    /// field returns false before locking. Otherwise acquire the lock
    /// (seam), enter the TLS guard (tag 0x15, recorded), copy the param
    /// field and triple into the global, and walk items/elements: for
    /// flag-3 forms of type 0x11, set the current element (seam), set the
    /// context from the item (seam), evaluate (seam; true sets the
    /// result), then reset (0) and activate (1) the sub-object (seams).
    /// The restart flag breaks the element loop, and afterwards restarts
    /// the item walk from the head (then advances once, as in canon).
    /// Finally clear the global field, set the context to 0, leave the
    /// guard, unlock, and return the result.
    pub fn run(&mut self, param: Option<&ParamF4>) -> bool {
        self.restart_flag = false;
        let param = match param {
            Some(p) => p,
            None => return false,
        };
        let p3c = param.field_3c;
        if p3c == 0 {
            return false;
        }
        self.lock.acquire_log.push(0);
        self.lock.count += 1;
        self.lock.owner = 1;
        self.tls_log.push(0x15);
        self.glob.field_3c = p3c;
        self.glob.triple = param.triple;
        let mut result = false;
        let mut node_pos = self.head;
        while let Some(nidx) = node_pos {
            let item_idx = match self.nodes[nidx].item {
                Some(i) => i,
                None => break,
            };
            let mut epos = self.items[item_idx].head;
            while let Some(eidx) = epos {
                let elem_idx = match self.items[item_idx].elems[eidx].elem {
                    Some(e) => e,
                    None => break,
                };
                epos = self.items[item_idx].elems[eidx].next;
                let form = self.elems[elem_idx].form.clone();
                if let Some(form) = form {
                    let (flag3, ty) = {
                        let f = form.borrow();
                        ((f.flags >> 3) & 1 == 1, f.type_id)
                    };
                    if flag3 {
                        if ty == 0x11 {
                            self.glob.set_current_log.push(elem_idx);
                            let ctx = self.items[item_idx].field_08;
                            self.glob.set_context_log.push(ctx);
                            self.elems[elem_idx].compute_calls.push(param.field_3c);
                            let evaluated = {
                                let mut f = form.borrow_mut();
                                f.eval_calls.push(self.elems[elem_idx].compute_result);
                                f.eval
                            };
                            if evaluated {
                                result = true;
                            }
                            self.glob.sub_reset_log.push(0);
                            self.glob.sub_activate_log.push(1);
                        }
                        if self.restart_flag {
                            break;
                        }
                    }
                }
            }
            if self.restart_flag {
                node_pos = self.head;
                self.restart_flag = false;
            }
            node_pos = node_pos.and_then(|i| self.nodes[i].next);
        }
        self.glob.field_3c = 0;
        self.glob.set_context_log.push(0);
        self.tls_log.push(0);
        self.lock.unlock();
        result
    }
}

impl Default for OwnerF4 {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x0047d400: armor value computation ----

/// Form stub for the value computation.
pub struct FormD {
    /// Identity token (passed to the count seam).
    pub id: usize,
    /// Type byte (0x18 gates the computation).
    pub type_id: u8,
    /// Percentage field at +0x176.
    pub percentage: u16,
}

/// Owner holding the form.
pub struct OwnerD {
    /// The form.
    pub form: Option<FormD>,
}

/// Ceiling-like helper from canon: whole = (float)(int)value;
/// returns whole when whole - value >= 0, else whole + 1.
/// The (int) cast of an out-of-range value is undefined in canon;
/// the draft uses the saturating Rust cast.
pub fn ceil_like(value: f32) -> f32 {
    let whole = value as i32 as f32;
    if whole - value >= 0.0 {
        whole
    } else {
        whole + 1.0
    }
}

impl OwnerD {
    /// 0x0047d400: result starts at -1.0. For a type-0x18 form: count
    /// from the count seam; per-unit is 0.0 when the count is 0.0, else
    /// (double)mode_value(0) / count; the percentage field divided by
    /// 100.0 (truncated to u16) and the per-unit value go through the
    /// adjust seam. The result passes through the ceiling-like helper.
    /// A null form is dereferenced in canon (undefined behavior, out of
    /// scope); the draft then returns the helper applied to -1.0.
    pub fn compute(
        &self,
        count_of: &mut dyn FnMut(usize) -> u32,
        mode_value: &mut dyn FnMut(i32) -> f32,
        adjust: &mut dyn FnMut(u16, f32) -> f32,
    ) -> f32 {
        let mut result = -1.0f32;
        if let Some(form) = &self.form {
            if form.type_id == 0x18 {
                let count = count_of(form.id) as f32;
                let per_unit: f64 = if count == 0.0 {
                    0.0
                } else {
                    mode_value(0) as f64 / count as f64
                };
                let percentage = form.percentage as f32 / 100.0;
                result = adjust(percentage as u16, per_unit as f32);
            }
        }
        ceil_like(result)
    }
}
