//! Module group E: eight drafted functions from the 0x005a0000 staging file.
//! Hex addresses in comments are evidence pointers to the canon bodies.



// ---- 0x005a4b00: current-process target id ----------------------------------
// Trace: no current process -> when input present, its alt-id routine;
// current with mode 2 -> same fallback. Otherwise dispatch on the mode
// (the mode is queried again for the switch): 1 -> via location object's
// id routine; 0 -> via reference's id routine; 6 -> via input's object;
// 3 -> input's virtual slot; 4/5 -> when the input's process is owned by
// this, the process target's id (or the input's own when no target), else
// when the input is the global player handle and flag20 == 0x1c, the
// +0x9C field object's id when present.
pub trait ProcessSeams {
    fn current_process(&mut self) -> usize;
    fn process_mode(&mut self, proc_: usize) -> i32;
    fn proc_location(&mut self, proc_: usize) -> usize;
    fn location_id(&mut self, loc: usize) -> i32;
    fn proc_reference(&mut self, proc_: usize) -> usize;
    fn reference_id(&mut self, ref_: usize) -> i32;
    fn input_object(&mut self, input: usize) -> usize;
    fn object_id(&mut self, obj: usize) -> i32;
    fn input_virtual_id(&mut self, input: usize) -> i32;
    fn input_process(&mut self, input: usize) -> usize;
    fn process_owner(&mut self, proc_: usize) -> usize;
    fn process_target(&mut self, proc_: usize) -> usize;
    fn input_alt_id(&mut self, input: usize) -> i32;
}

// 0x005a4b00
pub fn current_target_id<S: ProcessSeams>(
    this: usize,
    input: usize,
    player_handle: usize,
    flag20: u32,
    field9c: usize,
    seams: &mut S,
) -> i32 {
    let mut result = 0i32;
    let current = seams.current_process();
    if current != 0 && seams.process_mode(current) != 2 {
        match seams.process_mode(current) {
            1 => {
                let loc = seams.proc_location(current);
                if loc != 0 {
                    result = seams.location_id(loc);
                }
            }
            0 => {
                let ref_ = seams.proc_reference(current);
                if ref_ != 0 {
                    result = seams.reference_id(ref_);
                }
            }
            6 => {
                if input != 0 {
                    let obj = seams.input_object(input);
                    if obj != 0 {
                        result = seams.object_id(obj);
                    }
                }
            }
            3 => {
                if input != 0 {
                    result = seams.input_virtual_id(input);
                }
            }
            4 | 5 => {
                let proc_ = if input != 0 { seams.input_process(input) } else { 0 };
                if input != 0 && proc_ != 0 && seams.process_owner(proc_) == this {
                    let target = seams.process_target(proc_);
                    if target != 0 {
                        result = seams.object_id(target);
                    } else {
                        result = seams.object_id(input);
                    }
                } else if input == player_handle && flag20 == 0x1c {
                    if field9c != 0 {
                        result = seams.object_id(field9c);
                    }
                }
            }
            _ => {}
        }
    } else if input != 0 {
        result = seams.input_alt_id(input);
    }
    result
}

