// Named-seam helper: a call whose callee is identified only by name in the
// canon trace is issued with callee address 0 and the tag as args[0].
// Tag numbers are defined in MAPPING.md section 3; they are not addresses.

use crate::process_model::{seam_call, Obj, Seam};

pub fn tagged(seam: Seam, obj: &mut Obj, tag: i64, args: &[i64]) -> i64 {
    let mut full: Vec<i64> = Vec::with_capacity(args.len() + 1);
    full.push(tag);
    full.extend_from_slice(args);
    seam_call(seam, 0, obj, &full)
}
