//! p07: split from m07 for the 400-line module rule.

use std::cell::RefCell;
use std::rc::Rc;

// ---- 0x00471ef0: sequence build (also the m03/m08 seam target) ----

/// Scene object for the build.
pub struct Scene {
    /// Identity token.
    pub id: usize,
    /// Reference count.
    pub refs: i32,
    /// Whether the delete seam fired.
    pub deleted: bool,
    /// Name.
    pub name: String,
    /// Translation (set from the global point seam constant).
    pub translation: [u32; 3],
    /// Rotation (set from the global matrix seam constant).
    pub rotation: [[f32; 3]; 3],
    /// Parent scene id.
    pub parent: Option<usize>,
    /// Whether the node cast succeeds.
    pub is_node: bool,
    /// Extra object from the extra lookup seam field.
    pub extra: Option<Rc<RefCell<Scene>>>,
    /// Clone result of this scene (clone seam field).
    pub clone_result: Option<Rc<RefCell<Scene>>>,
    /// Animation presence seam field.
    pub has_anim: bool,
    /// Type check seam field.
    pub is_type_result: bool,
    /// Recorded mode seam calls.
    pub mode_log: Vec<u32>,
    /// Recorded refresh seam calls.
    pub refresh_count: u32,
    /// Recorded add-object seam calls (child ids).
    pub add_log: Vec<usize>,
    /// Whether the texture swap seam was applied.
    pub swap_applied: bool,
    /// Whether the update seam was applied.
    pub update_applied: bool,
    /// Whether the extra registration clear seam ran.
    pub register_cleared: bool,
    /// Recorded set-extra seam calls (extra ids).
    pub extra_set_log: Vec<usize>,
}

impl Scene {
    /// New scene with the given id.
    pub fn new(id: usize) -> Self {
        Self {
            id,
            refs: 0,
            deleted: false,
            name: String::new(),
            translation: [0; 3],
            rotation: [[0.0; 3]; 3],
            parent: None,
            is_node: false,
            extra: None,
            clone_result: None,
            has_anim: false,
            is_type_result: false,
            mode_log: Vec::new(),
            refresh_count: 0,
            add_log: Vec::new(),
            swap_applied: false,
            update_applied: false,
            register_cleared: false,
            extra_set_log: Vec::new(),
        }
    }
}

/// Clone context (constructor seam runs with the scale; the draft logs
/// construction/destruction in the caller's log).
pub struct CloneCtx {
    /// Scale passed at construction.
    pub scale: f32,
}

/// Form stub for the build.
pub struct FormS {
    /// Update check seam result.
    pub check_update: bool,
}

/// Model stub for the build.
pub struct ModelS {
    /// Model file path.
    pub path: Option<String>,
    /// Whether the texture-swap cast succeeds.
    pub swap: bool,
}

/// Actor stub for the build.
pub struct ActorS {
    /// Identity token.
    pub id: usize,
    /// Scene from the actor scene seam.
    pub scene: Option<Rc<RefCell<Scene>>>,
}

/// Free-function seams of the build.
pub trait SeqSeams {
    /// Variant check seam on the loaded scene.
    fn is_variant(&mut self, loaded: &Scene) -> bool;
    /// World clone seam.
    fn world_clone(&mut self, loaded: &Scene, ctx: &CloneCtx) -> Option<Rc<RefCell<Scene>>>;
    /// Attach seam: (loaded, result, slot, actor).
    fn attach(&mut self, loaded: &Scene, result: &Scene, slot: i32, actor: usize);
    /// Finalize seam on the result.
    fn finalize(&mut self, result: &Scene);
    /// Merge seam: (target, result, loaded, slot).
    fn merge(&mut self, target: &Scene, result: &Scene, loaded: &Scene, slot: i32);
    /// Attach-point lookup seam: (target, key token) -> scene.
    fn find_attach(&mut self, target: &Scene, key: usize) -> Option<Rc<RefCell<Scene>>>;
    /// Log seam: (name).
    fn log_line(&mut self, name: &str);
}

/// 0x00471ef0: build a sequence scene. Null model/actor, or a null or
/// empty model path, or a null target (root, else the actor scene
/// seam) return null. Load the scene (seam), create the clone context
/// (1.0), then take the world clone (variant seam) into a retained
/// holder or clone the loaded scene (seam field). Apply the texture
/// swap when the model cast succeeds; run the update seam when the
/// form requests it; attach (seam); finalize (seam); take the extra
/// (seam field) into a retained holder, clear the registration, and
/// when an extra exists set it back (seam) and release it manually.
/// For a present result: set the mode (7) when the type check seam
/// field passes, copy the global point/matrix seam constants, then
/// either log (animation present, seam) or merge (seam) and attach
/// into the target (slot key table seam inputs) when it is a parentless
/// node; finally refresh (seam). Retained holders and the context are
/// destroyed at exit (logged). A null load in canon flows into the
/// variant check on a null scene (outside the modeled seams); the
/// draft returns null there.
#[allow(clippy::too_many_arguments)]
pub fn build_sequence(
    form: Option<&FormS>,
    model: Option<&ModelS>,
    slot: i32,
    actor: Option<&ActorS>,
    root: Option<Rc<RefCell<Scene>>>,
    loader: &mut dyn FnMut(&str) -> Option<Rc<RefCell<Scene>>>,
    seams: &mut dyn SeqSeams,
    slot_map: &[i32],
    slot_keys: &[usize],
    global_point: [u32; 3],
    global_matrix: [[f32; 3]; 3],
    ctx_log: &mut Vec<String>,
) -> Option<Rc<RefCell<Scene>>> {
    let model = model?;
    let actor = actor?;
    let path = model.path.as_ref()?;
    if path.is_empty() {
        return None;
    }
    let target = match root {
        Some(r) => r,
        None => actor.scene.clone()?,
    };
    let loaded = loader(path)?;
    ctx_log.push("ctx_new".to_string());
    let ctx = CloneCtx { scale: 1.0 };
    let variant = seams.is_variant(&loaded.borrow());
    let mut retained: Option<Rc<RefCell<Scene>>> = None;
    let result: Option<Rc<RefCell<Scene>>> = if variant {
        let cloned = seams.world_clone(&loaded.borrow(), &ctx);
        if let Some(c) = &cloned {
            c.borrow_mut().refs += 1;
            retained = Some(c.clone());
        }
        cloned
    } else {
        loaded.borrow().clone_result.clone()
    };
    if let Some(result) = &result {
        if model.swap {
            result.borrow_mut().swap_applied = true;
        }
        if let Some(f) = form {
            if f.check_update {
                result.borrow_mut().update_applied = true;
            }
        }
        seams.attach(&loaded.borrow(), &result.borrow(), slot, actor.id);
        seams.finalize(&result.borrow());
        let extra = result.borrow().extra.clone();
        result.borrow_mut().register_cleared = true;
        if let Some(extra) = extra {
            extra.borrow_mut().refs += 1;
            result.borrow_mut().extra_set_log.push(extra.borrow().id);
            let mut e = extra.borrow_mut();
            e.refs -= 1;
            if e.refs == 0 {
                e.deleted = true;
            }
        }
        let is_type = result.borrow().is_type_result;
        if is_type {
            result.borrow_mut().mode_log.push(7);
        }
        result.borrow_mut().translation = global_point;
        result.borrow_mut().rotation = global_matrix;
        if result.borrow().has_anim {
            let name = result.borrow().name.clone();
            seams.log_line(&name);
        } else {
            seams.merge(&target.borrow(), &result.borrow(), &loaded.borrow(), slot);
            let (is_node, parent) = {
                let r = result.borrow();
                (r.is_node, r.parent)
            };
            if is_node && parent.is_none() {
                let mut attach: Option<Rc<RefCell<Scene>>> = None;
                if slot != -1 {
                    if let Some(mapped) = slot_map.get(slot as usize) {
                        if *mapped != -1 {
                            if let Some(key) = slot_keys.get(*mapped as usize) {
                                attach = seams.find_attach(&target.borrow(), *key);
                            }
                        }
                    }
                }
                match attach {
                    Some(a) => a.borrow_mut().add_log.push(result.borrow().id),
                    None => target.borrow_mut().add_log.push(result.borrow().id),
                }
            }
        }
        result.borrow_mut().refresh_count += 1;
    }
    if let Some(r) = &retained {
        let mut b = r.borrow_mut();
        b.refs -= 1;
        if b.refs == 0 {
            b.deleted = true;
        }
    }
    ctx_log.push("ctx_drop".to_string());
    result
}

// ---- 0x00471ca0: entry scene load ----

/// Load options (constructor seam with a mode; scales set to 1.0).
pub struct LoadOptions {
    /// Mode passed at construction.
    pub mode: u32,
    /// Scale triple.
    pub scale: [f32; 3],
}

/// Scene for entry loads.
pub struct SceneL {
    /// Identity token.
    pub id: usize,
    /// Translation.
    pub translation: [u32; 3],
    /// Rotation.
    pub rotation: [[f32; 3]; 3],
    /// Recorded mode seam calls.
    pub mode_log: Vec<u32>,
    /// Recorded root apply seam calls (scene ids).
    pub apply_log: Vec<usize>,
}

impl SceneL {
    /// New scene.
    pub fn new(id: usize) -> Self {
        Self { id, translation: [0; 3], rotation: [[0.0; 3]; 3], mode_log: Vec::new(), apply_log: Vec::new() }
    }
}

/// Model form stub for entry loads.
pub struct ModelL {
    /// Variant seam result.
    pub variant: bool,
    /// Clone seam result.
    pub clone_result: Option<Rc<RefCell<SceneL>>>,
}

/// Entry: existing scene, attachment provider, update owner.
pub struct EntryL {
    /// Existing scene token (non-null blocks the load).
    pub existing: Option<usize>,
    /// Attachment root seam result: Some(root) when a provider exists.
    pub attachment_root: Option<Option<Rc<RefCell<SceneL>>>>,
    /// Update check seam result when an update owner exists.
    pub update_check: Option<bool>,
}

impl Default for EntryL {
    fn default() -> Self {
        Self { existing: None, attachment_root: None, update_check: None }
    }
}

/// Owner with 4 entries.
pub struct OwnerL {
    /// Entries.
    pub entries: [EntryL; 4],
}

impl OwnerL {
    /// Empty owner.
    pub fn new() -> Self {
        Self { entries: std::array::from_fn(|_| EntryL::default()) }
    }

    /// 0x00471ca0: an existing scene, a null enabled flag, or a null
    /// model returns null (the draft takes `enabled` as bool). Build
    /// load options (mode 0x101), take the world clone (variant seam)
    /// into a retained holder or clone the model (seam field). For a
    /// present scene: set the mode (7) when the type seam passes, copy
    /// the global point/matrix seam constants, apply via the attachment
    /// root when one exists (seam), and run the update seam when the
    /// update owner requests it. Options and the retained holder are
    /// destroyed at exit (logged). An out-of-range index is undefined
    /// in canon; the draft indexes directly.
    #[allow(clippy::too_many_arguments)]
    pub fn load_entry(
        &mut self,
        index: usize,
        enabled: bool,
        model: Option<&ModelL>,
        world_clone: &mut dyn FnMut(&ModelL, &LoadOptions) -> Option<Rc<RefCell<SceneL>>>,
        is_type: &mut dyn FnMut(&SceneL) -> bool,
        update: &mut dyn FnMut(&SceneL),
        ctx_log: &mut Vec<String>,
        global_point: [u32; 3],
        global_matrix: [[f32; 3]; 3],
    ) -> Option<Rc<RefCell<SceneL>>> {
        let model = model?;
        if self.entries[index].existing.is_some() || !enabled {
            return None;
        }
        ctx_log.push("options_new".to_string());
        let options = LoadOptions { mode: 0x101, scale: [1.0, 1.0, 1.0] };
        let scene: Option<Rc<RefCell<SceneL>>> = if model.variant {
            world_clone(model, &options)
        } else {
            model.clone_result.clone()
        };
        if let Some(scene) = &scene {
            if is_type(&scene.borrow()) {
                scene.borrow_mut().mode_log.push(7);
            }
            scene.borrow_mut().translation = global_point;
            scene.borrow_mut().rotation = global_matrix;
            if let Some(root) = &self.entries[index].attachment_root {
                if let Some(root) = root {
                    root.borrow_mut().apply_log.push(scene.borrow().id);
                }
            }
            if self.entries[index].update_check == Some(true) {
                update(&scene.borrow());
            }
        }
        ctx_log.push("options_drop".to_string());
        scene
    }
}

impl Default for OwnerL {
    fn default() -> Self {
        Self::new()
    }
}
