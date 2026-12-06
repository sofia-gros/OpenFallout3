// ---- 0x005b4a00: attach a loaded model ----------------------------------------------
// Trace: load the model through the global loader seam; null -> return.
// Clear the object slot; when not (flag 1 and manager present and manager
// load succeeds): adopt directly when refs <= 2, else when flag 2, adopt
// the processed clone. No object -> return. Flag 4: span via the 0x005b3b10
// routine; a span != -1 clamps to at least 0.1 and becomes the distance.
// Then: child node fixup, set pos/rot/|scale| (double fabs), world-register
// or attach branch on the global toggle, two post routines, and when a
// parent exists compute the relative transform (parent world inverse
// applied to the local transform — seam composition).
pub trait AttachModelSeams {
    fn load_model(&mut self) -> usize;
    fn manager_load(&mut self, loaded: usize) -> Option<usize>;
    fn refs_of(&mut self, obj: usize) -> i32;
    fn process_clone(&mut self, loaded: usize) -> usize;
    fn child_node(&mut self, obj: usize) -> usize;
    fn child_fixup(&mut self, child: usize);
    fn set_pos(&mut self, obj: usize, pos: [f32; 3]);
    fn set_rot(&mut self, obj: usize, rot: [f32; 9]);
    fn set_scale(&mut self, obj: usize, scale: f32);
    fn world_toggle(&mut self) -> bool;
    fn world_register(&mut self, obj: usize, node: usize);
    fn attach_to_node(&mut self, node: usize, obj: usize);
    fn post_attach(&mut self, obj: usize);
    fn post_routine_a(&mut self, obj: usize);
    fn post_routine_b(&mut self, obj: usize);
    fn parent_world_inverse(&mut self, parent: usize) -> usize;
    fn compose_relative(&mut self, inv: usize, rot: [f32; 9], pos: [f32; 3], scale: f32) -> usize;
    // the span routine of 0x005b3b10 applied to the object
    fn span_of(&mut self, obj: usize) -> f32;
}

pub struct AttachOwner {
    pub object: usize,
    pub distance: f32,
    pub parent: usize,
    pub relative: usize,
}

// 0x005b4a00
pub fn attach_loaded_model<S: AttachModelSeams>(
    owner: &mut AttachOwner,
    node: usize,
    rot: [f32; 9],
    pos: [f32; 3],
    scale: f32,
    flags: i32,
    manager_present: bool,
    seams: &mut S,
) {
    let loaded = seams.load_model();
    if loaded == 0 {
        return;
    }
    owner.object = 0;
    let manager_ok = if flags & 1 != 0 && manager_present {
        seams.manager_load(loaded)
    } else {
        None
    };
    match manager_ok {
        Some(obj) => owner.object = obj,
        None => {
            if seams.refs_of(loaded) <= 2 {
                owner.object = loaded;
            } else if flags & 2 != 0 {
                let cloned = seams.process_clone(loaded);
                owner.object = cloned;
            }
        }
    }
    if owner.object == 0 {
        return;
    }
    let object = owner.object;
    if flags & 4 != 0 {
        let d = seams.span_of(object);
        if d != -1.0 {
            let mut d = d;
            if d < 0.1 {
                d = 0.1;
            }
            owner.distance = d;
        }
    }
    let child = seams.child_node(object);
    if child != 0 {
        seams.child_fixup(child);
    }
    let abs_scale = (scale as f64).abs() as f32;
    seams.set_pos(object, pos);
    seams.set_rot(object, rot);
    seams.set_scale(object, abs_scale);
    if seams.world_toggle() {
        seams.world_register(object, node);
    } else {
        seams.attach_to_node(node, object);
        seams.post_attach(object);
    }
    seams.post_routine_a(object);
    seams.post_routine_b(object);
    if owner.parent != 0 {
        let inv = seams.parent_world_inverse(owner.parent);
        owner.relative = seams.compose_relative(inv, rot, pos, scale);
    }
}

