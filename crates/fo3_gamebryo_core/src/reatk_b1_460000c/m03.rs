//! m03: 0x00460ba0, 0x00473ab0, 0x004617a0, 0x0047f4b0, 0x0047d400.
//! Unidentified callees/constants are named seams; no invented values.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x00460ba0: idle animation constructor ----

/// Loaded model: reference count and user count are tracked separately.
pub struct KfModel {
    /// Reference count (smart-pointer assignments).
    pub refs: i32,
    /// User count (incremented once for owner loads).
    pub users: i32,
}

/// Idle form stub.
pub struct FormStub {
    /// Identity token.
    pub id: usize,
    /// Model-name token passed to the format seam.
    pub model_name: usize,
}

/// Actor stub: palette token plus the flag set on sequence build.
pub struct ActorStub {
    /// Object palette token.
    pub palette: usize,
    /// Flag at +0x142, set true after each built sequence.
    pub flag_142: bool,
}

/// Seams for the idle animation constructor.
pub struct IdleSeams<'a> {
    /// Sub-idle lookup seam: (idle form id, index) -> sub form token.
    pub sub_idle: &'a mut dyn FnMut(usize, i32) -> Option<usize>,
    /// Filename format seam: model-name token -> filename.
    pub format_name: &'a mut dyn FnMut(usize) -> String,
    /// Owner load seam: filename -> model.
    pub load_with_owner: &'a mut dyn FnMut(&str) -> Option<Rc<RefCell<KfModel>>>,
    /// Direct load seam: filename -> model.
    pub load_direct: &'a mut dyn FnMut(&str) -> Option<Rc<RefCell<KfModel>>>,
    /// Sequence build seam: sub form token -> sequence token.
    pub build_seq: &'a mut dyn FnMut(usize) -> Option<usize>,
    /// Palette apply seam: (sequence token, palette token).
    pub apply_palette: &'a mut dyn FnMut(usize, usize),
}

/// Idle animation object.
pub struct IdleAnim {
    /// Ready flag (1 when a model loaded).
    pub ready: i32,
    /// Type argument.
    pub kind: i32,
    /// Loaded model.
    pub model: Option<Rc<RefCell<KfModel>>>,
    /// Section argument.
    pub section: i32,
    /// Main sequence (assigned null by the body).
    pub sequence: Option<usize>,
    /// Sub-idle form tokens.
    pub idles: [Option<usize>; 2],
    /// Built sequence tokens.
    pub sequences: [Option<usize>; 2],
    /// Idle form token.
    pub idle_form: usize,
    /// Animation argument.
    pub animation: i32,
    /// Actor.
    pub actor: Option<ActorStub>,
}

impl IdleAnim {
    /// 0x00460ba0: the refcounted base increments the global live counter
    /// seam (`live`). Body order: sequence=null; section/type/idle stored;
    /// both sub-idles resolved and their sequences nulled; animation and
    /// actor stored; filename formatted (seam); model loaded via the owner
    /// seam (not forced) or the direct seam (forced). If a model loaded:
    /// for each sub-idle with an actor, build its sequence (seam), apply
    /// the palette (seam) and set the actor flag; then, for owner loads,
    /// increment the model user count; ready=1. Otherwise ready=0.
    /// Assigning the model smart pointer increments its ref count.
    #[allow(clippy::too_many_arguments)]
    pub fn new(
        idle: &FormStub,
        section_arg: i32,
        type_arg: i32,
        actor_arg: Option<ActorStub>,
        force_load: bool,
        animation_arg: i32,
        live: &mut i32,
        seams: &mut IdleSeams,
    ) -> Self {
        *live += 1;
        let mut idles = [None, None];
        let mut sequences = [None, None];
        for i in 0..2 {
            idles[i] = (seams.sub_idle)(idle.id, i as i32);
            sequences[i] = None;
        }
        let filename = (seams.format_name)(idle.model_name);
        let model = if !force_load {
            (seams.load_with_owner)(&filename)
        } else {
            (seams.load_direct)(&filename)
        };
        let mut actor = actor_arg;
        let ready = match &model {
            Some(m) => {
                m.borrow_mut().refs += 1;
                for i in 0..2 {
                    if let (Some(_sub), Some(a)) = (idles[i], &mut actor) {
                        let seq = (seams.build_seq)(idles[i].unwrap());
                        sequences[i] = seq;
                        (seams.apply_palette)(seq.unwrap_or(0), a.palette);
                        a.flag_142 = true;
                    }
                }
                if !force_load {
                    m.borrow_mut().users += 1;
                }
                1
            }
            None => 0,
        };
        Self {
            ready,
            kind: type_arg,
            model,
            section: section_arg,
            sequence: None,
            idles,
            sequences,
            idle_form: idle.id,
            animation: animation_arg,
            actor,
        }
    }
}

// ---- 0x00473ab0: biped attach ----

/// Node RTTI token (global at 0x0116eeec).
pub const NODE_RTTI: usize = 0x0116eeec;

/// Attachable object stub.
pub struct AttachObj {
    /// Identity token.
    pub id: usize,
    /// RTTI chain (node cast checks for the node token).
    pub rtti_chain: Vec<usize>,
    /// Children (used when the object is a node).
    pub children: Vec<AttachObj>,
}

/// Root stub: search result and fallback scene token.
pub struct RootStub {
    /// Node found by the root search seam, if any.
    pub found: Option<usize>,
    /// Fallback scene token (+0x18).
    pub fallback: usize,
}

/// Biped part stub.
pub struct PartStub {
    /// Whether the part has animation (set by the check seam).
    pub has_anim: bool,
}

/// Seams for the attach operation.
pub struct AttachSeams<'a> {
    /// Animation check seam: object token -> bool.
    pub has_anim: &'a mut dyn FnMut(usize) -> bool,
    /// Part attach seam: (object token, parent token) -> result token.
    pub attach_part: &'a mut dyn FnMut(usize, Option<usize>) -> Option<usize>,
    /// Recorded release of the original object when replaced.
    pub release_log: Vec<usize>,
}

/// Attacher: root plus 20 biped parts.
pub struct Attacher {
    /// Root (null returns the object unchanged).
    pub root: Option<RootStub>,
    /// Parts.
    pub parts: [PartStub; 20],
}

impl Attacher {
    /// 0x00473ab0: a null object returns null (modeled by the caller).
    /// The part's animation flag is set from the check seam. Without a
    /// root, return the object. With animation: the attach parent is the
    /// root search result or the root fallback; a node object attaches
    /// every child (parent null, last result wins), a non-node attaches
    /// itself with that parent. A changed result releases the original
    /// object (recorded). Without animation the result is null.
    pub fn attach(
        &mut self,
        obj: &AttachObj,
        index: usize,
        _a3: bool,
        _a4: bool,
        _face: usize,
        seams: &mut AttachSeams,
    ) -> Option<usize> {
        let result = obj.id;
        let is_node = obj.rtti_chain.contains(&NODE_RTTI);
        self.parts[index].has_anim = (seams.has_anim)(obj.id);
        let root = match &self.root {
            Some(r) => r,
            None => return Some(result),
        };
        if self.parts[index].has_anim {
            let sp_attach = root.found.or(Some(root.fallback));
            let mut skinned: Option<usize> = None;
            if is_node {
                for child in &obj.children {
                    skinned = (seams.attach_part)(child.id, None);
                }
            } else {
                skinned = (seams.attach_part)(obj.id, sp_attach);
            }
            let result = skinned;
            if result != Some(obj.id) {
                seams.release_log.push(obj.id);
            }
            result
        } else {
            None
        }
    }
}


/// Re-export of the split part (400-line module rule).
pub use super::p03::*;
