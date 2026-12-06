//! Band B: 0x005a0070, 0x005ae510, 0x005a55b0.

// ---- 0x005a0070: guarded apply -------------------------------------------
// Trace: a guard sets the thread-local slot to 0x1e on entry and restores
// the old value on exit (all paths). If the global enable byte is set, a
// holder is fetched with argument 1; if the holder's flag byte is set and
// (the pointed value is not > 0.0, short-circuiting the check call, or the
// check routine passes), the virtual apply runs with the value, then the
// forward routine runs with (pointer, count as unsigned).
pub trait GuardedApplySeams {
    fn enabled(&mut self) -> bool;
    fn fetch_holder(&mut self, arg: i32) -> bool; // returns holder flag byte
    fn check(&mut self) -> bool;
    fn apply_virtual(&mut self, value: f32);
    fn forward(&mut self, count: u32);
}

pub fn guarded_apply<S: GuardedApplySeams>(
    tls_slot: &mut i32,
    value: &f32,
    count: i32,
    seams: &mut S,
) {
    let old = *tls_slot;
    *tls_slot = 0x1e;
    if seams.enabled() {
        if seams.fetch_holder(1) {
            if !(*value > 0.0f32) || seams.check() {
                seams.apply_virtual(*value);
                seams.forward(count as u32);
            }
        }
    }
    *tls_slot = old;
}

// ---- 0x005ae510: condition evaluation ------------------------------------
// Trace: result=false, evaluated=0.0, actual=subject_ref, subject=target,
// special=false. Mode switch reshuffles actual/subject (see arms). If the
// data parameter is absent and the resolve seam succeeds, parameter becomes
// subject. The descriptor entry for data.function gates evaluation: entry
// must have an eval routine and (not needs_ref or actual present). On eval
// success the comparison value is the global's value when a global exists
// and flags&4, else the inline value; the compare seam decides result. On
// failure, function+0x1000 == 0x104c with comparison 2|3, or == 0x1193,
// sets special.
pub type RefId = u32; // 0 = absent

#[derive(Clone, Copy, Default)]
pub struct ConditionData {
    pub function: u16,
    pub param: RefId,
    pub param2: u32, // opaque payload token
}

#[derive(Clone, Copy, Default)]
pub struct EvalEntry {
    pub has_eval: bool,
    pub needs_ref: bool,
}

pub trait ConditionSeams {
    fn resolve_param(&mut self, data: &ConditionData) -> bool;
    fn entry(&mut self, function: u16) -> EvalEntry;
    fn eval(&mut self, actual: RefId, parameter: RefId, param2: u32) -> Option<f64>;
    fn compare(&mut self, op: i32, evaluated: f32, comparison: f32) -> bool;
    fn is_actor(&mut self, r: RefId) -> bool;
    fn actor_target(&mut self, r: RefId) -> RefId;
    fn secondary_of(&mut self, r: RefId) -> RefId;
}

pub struct Condition {
    pub flags: u8,
    pub value: f32,
    pub global_value: Option<f32>,
    pub data: ConditionData,
    pub mode: u32,
    pub object: RefId,
}

impl Condition {
    pub fn comparison_op(&self) -> i32 {
        (self.flags >> 5) as i32
    }
    // 0x005ae510
    pub fn evaluate<S: ConditionSeams>(
        &self,
        subject_ref: RefId,
        target: RefId,
        seams: &mut S,
    ) -> (bool, bool) {
        let mut result = false;
        let mut special = false;
        let mut actual = subject_ref;
        let mut subject = target;
        match self.mode {
            0 => {}
            1 => {
                actual = subject;
                subject = subject_ref;
            }
            2 => {
                actual = self.object;
            }
            3 => {
                actual = 0;
                subject = subject_ref;
                if subject_ref != 0 && seams.is_actor(subject_ref) {
                    actual = seams.actor_target(subject_ref);
                }
            }
            4 => {
                actual = 0;
                subject = 0;
                if subject_ref != 0 {
                    actual = seams.secondary_of(subject_ref);
                }
            }
            _ => {}
        }
        let d = self.data;
        let mut parameter = d.param;
        if parameter == 0 && seams.resolve_param(&d) {
            parameter = subject;
        }
        let entry = seams.entry(d.function);
        if entry.has_eval && (!entry.needs_ref || actual != 0) {
            if let Some(evaluated) = seams.eval(actual, parameter, d.param2) {
                let comparison = match self.global_value {
                    Some(g) if self.flags & 4 != 0 => g,
                    _ => self.value,
                };
                result = seams.compare(self.comparison_op(), evaluated as f32, comparison);
                if !result {
                    let function = d.function as u32 + 0x1000;
                    match function {
                        0x104c => {
                            if self.comparison_op() == 2 || self.comparison_op() == 3 {
                                special = true;
                            }
                        }
                        0x1193 => {
                            special = true;
                        }
                        _ => {}
                    }
                }
            }
        }
        (result, special)
    }
}

// ---- 0x005a55b0: process target resolve ----------------------------------
// Trace: with no process, or process mode == 2, the input passes through
// (mode is not even queried when there is no process). Otherwise the mode
// is queried a second time for the switch: 0 -> linked result of the
// process (queried twice: test then assign); 6 -> input's secondary
// (queried twice likewise); 4|5 -> if input's link owner is this owner,
// the link target, or the input when the target is absent; 3 -> input.
pub trait ProcessSeams {
    fn mode(&mut self) -> u32;
    fn linked(&mut self) -> RefId;
    fn secondary(&mut self, input: RefId) -> RefId;
    fn link_owner(&mut self, input: RefId) -> Option<RefId>; // None: no link
    fn link_target(&mut self, input: RefId) -> RefId;
}

pub fn process_target<S: ProcessSeams>(
    has_process: bool,
    owner_id: RefId,
    input: RefId,
    seams: &mut S,
) -> RefId {
    let mut result = 0;
    if !has_process || seams.mode() == 2 {
        if input != 0 {
            result = input;
        }
    } else {
        match seams.mode() {
            0 => {
                if seams.linked() != 0 {
                    result = seams.linked();
                }
            }
            6 => {
                if input != 0 && seams.secondary(input) != 0 {
                    result = seams.secondary(input);
                }
            }
            4 | 5 => {
                if input != 0 {
                    if let Some(owner) = seams.link_owner(input) {
                        if owner == owner_id {
                            let target = seams.link_target(input);
                            result = if target != 0 { target } else { input };
                        }
                    }
                }
            }
            3 => {
                if input != 0 {
                    result = input;
                }
            }
            _ => {}
        }
    }
    result
}
