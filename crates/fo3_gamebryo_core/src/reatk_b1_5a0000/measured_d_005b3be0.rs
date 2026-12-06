// ---- 0x005b3be0: play a named sequence, track max length ----------------------
// Trace: manager is cast from the node's +0x0C field (canon dereferences the
// node unchecked); no manager -> return; no sequence -> return; activate
// the sequence with (0, 0, 1.0, 0.0, 0, 0); then max-length fold on +0x30.
pub trait SequenceSeams {
    fn cast_manager(&mut self) -> usize;
    fn get_sequence(&mut self, manager: usize, name: &str) -> usize;
    fn activate(&mut self, sequence: usize);
    fn sequence_length(&mut self, sequence: usize) -> f32;
}

pub struct AnimOwner {
    pub max_length: f32, // +0x08
}

// 0x005b3be0
pub fn play_named_sequence<S: SequenceSeams>(owner: &mut AnimOwner, name: &str, seams: &mut S) {
    let manager = seams.cast_manager();
    if manager == 0 {
        return;
    }
    let sequence = seams.get_sequence(manager, name);
    if sequence == 0 {
        return;
    }
    seams.activate(sequence);
    let length = seams.sequence_length(sequence);
    if length > owner.max_length {
        owner.max_length = length;
    }
}

