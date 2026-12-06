// Module C: stream save/load swaps, viewer strings, callback fan-out, pose remap.
use crate::measured_b::locked_factory;

// --- 0x0094c260: save constraint frames with endian swap around the write.
pub fn save_constraint(endian: u8, frame_a: &mut [u32], frame_b: &mut [u32], f84: f32, f88: f32,
    swap: &mut dyn FnMut(&mut [u32]), save: &mut dyn FnMut(&str, f32), base: &mut dyn FnMut()) {
    if endian != 1 { swap(frame_a); swap(frame_b); }
    save("frameA", 0.0); save("frameB", 0.0);
    save("f84", f84); save("f88", f88);
    base();
    if endian != 1 { swap(frame_a); swap(frame_b); }
}
// --- 0x009475f0 / 0x009461b0: swap six words (or data swap) around a base call, twice-guarded by stream flag.
pub fn swap_around_base(flag: u8, mut words: Option<&mut [u32; 6]>, base: &mut dyn FnMut()) {
    if flag != 1 { if let Some(w) = words.as_deref_mut() { for x in w.iter_mut() { *x = x.swap_bytes(); } } }
    base();
    if flag != 1 { if let Some(w) = words { for x in w.iter_mut() { *x = x.swap_bytes(); } } }
}
// --- 0x0094d990: conditional single-word swap, base, then post steps.
pub fn conditional_swap(flag: u8, word: Option<u32>, created_flag: bool,
    base: &mut dyn FnMut(), post: &mut dyn FnMut(), finish: &mut dyn FnMut(bool)) -> Option<u32> {
    let mut w = word;
    if let Some(x) = &mut w { if flag != 1 { *x = x.swap_bytes(); } }
    base();
    if w.is_some() {
        post();
        finish(created_flag);
        if !created_flag && flag != 1 { if let Some(x) = &mut w { *x = x.swap_bytes(); } }
    }
    w
}
pub fn swap_word(w: &mut u32) { *w = w.swap_bytes(); }
// --- 0x00950dc0: load with array swap-out / swap-in.
pub fn load_with_swap(has_data: bool, stream_flag: u8, created_flag: bool,
    swap_out: &mut dyn FnMut(), fixup: &mut dyn FnMut(), base: &mut dyn FnMut(),
    store: &mut dyn FnMut(), set_flag: &mut dyn FnMut(bool)) {
    if has_data {
        swap_out();
        if stream_flag != 1 { fixup(); fixup(); }
    }
    base();
    if has_data {
        store(); store();
        set_flag(created_flag);
        if !created_flag && stream_flag != 1 { fixup(); fixup(); }
    }
}
// --- 0x0095a8e0: constraint atom defaults (constructor constants).
pub fn atom_defaults() -> [u16; 12] {
    // offsets E0,E2,E4,EC,EE,100,102,106,114,116,11A,128 in field order
    [17, 1, 1, 15, 1, 16, 1, 0, 16, 1, 0, 5]
}
// --- 0x0094bab0: kit-driven transform evaluation (all steps are seams; order is the trace).
pub fn kit_evaluate(steps: &mut dyn FnMut(&str)) {
    steps("v14"); steps("init");
    steps("build_first"); steps("build_second");
    steps("kit_set_first_translation"); steps("kit_apply_first");
    steps("kit_second_translation"); steps("kit_second_value");
    steps("kit_step1"); steps("kit_step2"); steps("kit_global"); steps("kit_step3"); steps("kit_step4");
}
// --- 0x00954530: register four callbacks, then notify per object list, then release.
pub fn callback_fanout(enabled: bool, has_source: bool, lists: &[Vec<usize>; 4],
    register: &mut dyn FnMut(u8), notify: &mut dyn FnMut(u8, usize), release: &mut dyn FnMut()) {
    if !enabled { return; }
    if !has_source { return; }
    register(0); register(1); register(2); register(3);
    for (cb, list) in lists.iter().enumerate() { for obj in list { notify(cb as u8, *obj); } }
    release();
}
// --- 0x0094ec70: viewer strings for a plane shape.
pub fn plane_viewer_strings(has_shape: bool, plane: [f64; 4], add: &mut dyn FnMut(String), base: &mut dyn FnMut()) {
    base();
    add("PlaneShapeRTTI".to_string());
    let p = if has_shape { plane } else { [0.0; 4] };
    add(format!("Normal:{}:{}:{}", p[0] * 6.999040126800537, p[1] * 6.999040126800537, p[2] * 6.999040126800537));
    add(format!("Constant:{}", p[3]));
}
// --- 0x0094bfe0: clone a 26-word block into a (possibly new) destination, then finish.
pub fn clone_block(source: &[i32; 26], dest: Option<&mut [i32; 26]>, arg: i32,
    make: &mut dyn FnMut() -> [i32; 26], finish: &mut dyn FnMut(&mut [i32; 26], i32)) -> Option<[i32; 26]> {
    let mut owned: Option<[i32; 26]> = None;
    let d: &mut [i32; 26] = match dest { Some(d) => d, None => { owned = Some(make()); owned.as_mut().unwrap() } };
    *d = *source;
    finish(d, arg);
    owned
}
// --- 0x00951c70: create, add, release, use; then masked flags read.
pub fn create_and_use(has_src: bool, chain_flags: Option<u32>, current_f10: u32,
    create: &mut dyn FnMut(), add: &mut dyn FnMut(), release_ref: &mut dyn FnMut(), use_src: &mut dyn FnMut()) -> u32 {
    if !has_src { return current_f10; }
    create(); add(); release_ref(); use_src();
    match chain_flags { Some(f) => f & 0x1f, None => current_f10 }
}
// --- Factories reusing the locked pattern (00945fb0, 0094e730, 009474b0):
pub fn factory_c<T: Default>(arg: i32, lock: &mut dyn FnMut(bool), init: &mut dyn FnMut(&mut T, i32)) -> T {
    locked_factory(arg, lock, init)
}
// --- 0x0095b330: parent remap construction.
pub fn build_parents(bone_count: i32, skeleton_parents: &[i32], remapping: &[i32]) -> Vec<i16> {
    let n = bone_count;
    let mut parents = vec![-1i16; n.max(0) as usize];
    if n as usize != skeleton_parents.len() {
        for i in 0..skeleton_parents.len() {
            let mapped = remapping[i];
            if mapped >= 0 {
                let mut ancestor = i as i32;
                let mut parent: i32 = -1;
                loop {
                    ancestor = skeleton_parents[ancestor as usize];
                    if ancestor < 0 { break; }
                    parent = remapping[ancestor as usize];
                    if parent >= 0 { break; }
                }
                parents[mapped as usize] = parent as i16;
            }
        }
    } else {
        for i in 0..skeleton_parents.len() { parents[i] = skeleton_parents[i] as i16; }
    }
    parents
}
