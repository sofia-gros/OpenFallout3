//! p06: split from m06 for the 400-line module rule.

// ---- 0x00472ce0: biped equip ----

/// Biped object slot.
#[derive(Clone, Copy, Default)]
pub struct BipObj {
    /// Parent form token.
    pub parent: Option<usize>,
    /// Model token.
    pub model: Option<usize>,
    /// Scene token.
    pub scene: Option<usize>,
    /// Animation flag (not touched by this trace).
    pub has_anim: bool,
}

/// Model stub (path via the get-path seam field).
pub struct ModelM {
    /// Model path.
    pub path: String,
}

/// Seams for equip, as boxed closures.
pub struct BipSeams {
    /// Biped-model lookup seam: form token -> biped form token.
    pub get_biped: Box<dyn FnMut(usize) -> Option<usize>>,
    /// Addon cast seam: form token -> present.
    pub cast_addon: Box<dyn FnMut(usize) -> bool>,
    /// Player check seam (global player object method).
    pub is_player: Box<dyn FnMut() -> bool>,
    /// First-person name seam: (model token, out buffer) -> has model.
    pub first_person_name: Box<dyn FnMut(usize, &mut String) -> bool>,
    /// Slot membership seam: (biped token, slot, check flag) -> bool.
    pub has_slot: Box<dyn FnMut(usize, i32, bool) -> bool>,
    /// Scene removal seam (0x00471020, drafted in this module).
    pub remove_scene: Box<dyn FnMut(usize)>,
    /// Global queued check seam.
    pub global_check: Box<dyn FnMut() -> bool>,
    /// Scene destroy seam.
    pub destroy_scene: Box<dyn FnMut(usize)>,
    /// Scene queue seam.
    pub queue_scene: Box<dyn FnMut(usize)>,
    /// Model unload seam: (path).
    pub unload: Box<dyn FnMut(String)>,
    /// Form clear seam (0x00472c60).
    pub clear_form: Box<dyn FnMut(Option<usize>)>,
    /// First-person store seam: (slot, filename) -> model token.
    pub store_fp: Box<dyn FnMut(i32, &str) -> usize>,
}

/// Biped animator: 20 object slots plus the model table for paths.
pub struct BipedAnim {
    /// Object slots.
    pub objects: [BipObj; 20],
    /// Models by token (index).
    pub models: Vec<ModelM>,
}

impl BipedAnim {
    /// Empty animator.
    pub fn new() -> Self {
        Self { objects: [BipObj::default(); 20], models: Vec::new() }
    }

    /// Remove-part helper: with a scene: remove it (seam); destroy it
    /// (seam) when the global check is false, else queue it (seam);
    /// unload the part's model by path (seam); clear the scene. With
    /// `clear`: clear the parent and set the model to the given one.
    /// A null model in the unload step is dereferenced in canon
    /// (undefined behavior, out of scope); the draft skips the unload.
    pub fn remove_part(&mut self, slot: usize, clear: bool, new_model: Option<usize>, seams: &mut BipSeams) {
        if let Some(scene) = self.objects[slot].scene {
            (seams.remove_scene)(scene);
            if !(seams.global_check)() {
                (seams.destroy_scene)(scene);
            } else {
                (seams.queue_scene)(scene);
            }
            if let Some(model) = self.objects[slot].model {
                let path = self.models.get(model).map(|m| m.path.clone()).unwrap_or_default();
                (seams.unload)(path);
            }
            self.objects[slot].scene = None;
        }
        if clear {
            self.objects[slot].parent = None;
            self.objects[slot].model = new_model;
        }
    }

    /// 0x00472ce0: resolve the biped form (seam) and the addon cast
    /// (seam). When a model is given and the player check (seam) holds,
    /// fetch the first-person filename (seam). With a biped form: first
    /// pass over all 20 slots — slots the form covers (check=false)
    /// whose parent differs are removed (when their parent casts to an
    /// addon) or cleared via the clear seam; second pass — the first
    /// covered slot (check=true) takes the form and model (the
    /// first-person model when present) and the pass breaks. Without a
    /// biped form but with an addon: remove the target slot, then set
    /// its parent and model the same way. Slot indices come from the
    /// caller; an out-of-range slot in canon is undefined behavior.
    pub fn equip(&mut self, form: usize, model: Option<usize>, slot: i32, seams: &mut BipSeams) {
        let biped = (seams.get_biped)(form);
        let addon = (seams.cast_addon)(form);
        let mut buffer = String::new();
        let mut has_first = false;
        if let Some(m) = model {
            if (seams.is_player)() {
                has_first = (seams.first_person_name)(m, &mut buffer);
            }
        }
        let mut model = model;
        if let Some(b) = biped {
            for i in 0..20 {
                if (seams.has_slot)(b, i, false) && self.objects[i as usize].parent != Some(form) {
                    let parent = self.objects[i as usize].parent;
                    if parent.is_some() && (seams.cast_addon)(parent.unwrap()) {
                        self.remove_part(i as usize, true, None, seams);
                    } else {
                        (seams.clear_form)(parent);
                    }
                }
            }
            for i in 0..20 {
                if (seams.has_slot)(b, i, true) {
                    if has_first {
                        model = Some((seams.store_fp)(i, &buffer));
                    }
                    self.objects[i as usize].parent = Some(form);
                    self.objects[i as usize].model = model;
                    break;
                }
            }
        } else if addon {
            let idx = slot as usize;
            self.remove_part(idx, true, None, seams);
            if has_first {
                model = Some((seams.store_fp)(slot, &buffer));
            }
            self.objects[idx].parent = Some(form);
            self.objects[idx].model = model;
        }
    }
}

impl Default for BipedAnim {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x0046d230: box extents rebuild ----

/// Geometry data for the box rebuild.
pub struct GeomDataB {
    /// Vertices.
    pub vertices: Vec<[f32; 3]>,
    /// Vertex count field (drives the second geometry's loop).
    pub vertex_count: u16,
    /// Bound center.
    pub bound_center: [f32; 3],
    /// Bound radius.
    pub bound_radius: f32,
    /// Recorded mark seam calls.
    pub mark_log: Vec<u32>,
}

/// Geometry: data plus propagate/refresh/update seam counters.
pub struct GeomB {
    /// Data.
    pub data: Option<Box<GeomDataB>>,
    /// Recorded propagate seam calls (flag records).
    pub propagate_log: Vec<[bool; 5]>,
    /// Recorded refresh seam calls.
    pub refresh_count: u32,
    /// Recorded update (vbc) seam calls.
    pub update_count: u32,
}

impl GeomB {
    /// Geometry with the given vertices.
    pub fn with_vertices(vertices: Vec<[f32; 3]>) -> Self {
        let count = vertices.len() as u16;
        Self {
            data: Some(Box::new(GeomDataB {
                vertices,
                vertex_count: count,
                bound_center: [0.0; 3],
                bound_radius: 0.0,
                mark_log: Vec::new(),
            })),
            propagate_log: Vec::new(),
            refresh_count: 0,
            update_count: 0,
        }
    }
}

/// Box object: extents plus three geometries.
pub struct BoxObj {
    /// Stored extents.
    pub extents: [f32; 3],
    /// Geometry at +0x24.
    pub geom24: Option<GeomB>,
    /// Geometry at +0x28.
    pub geom28: Option<GeomB>,
    /// Geometry at +0x2c.
    pub geom2c: Option<GeomB>,
}

impl BoxObj {
    /// Empty box.
    pub fn new() -> Self {
        Self { extents: [0.0; 3], geom24: None, geom28: None, geom2c: None }
    }

    /// 0x0046d230: take absolute values of the input extents (in place)
    /// and store them. Geometry +0x24: write the 8 box corners in canon
    /// order and mark (1). Geometry +0x28: clamp a copy of the extents
    /// to at least 0.01 per component, then for each of vertex_count
    /// vertices set each component's sign (±1) and multiply by the
    /// clamped extent, marking (1) inside the loop. Geometry +0x2c:
    /// pick the largest extent (y wins only when strictly greater than
    /// both x and z; z likewise; otherwise x), set geometry +0x24's
    /// bound (global point seam input, radius = max), propagate a zeroed
    /// flag record (+0x2c seam), refresh +0x24 (seam), update +0x2c
    /// (seam). A +0x2c geometry without +0x24 dereferences null in canon
    /// for the bound step (undefined behavior, out of scope); the draft
    /// skips the bound/refresh then.
    pub fn set_extents(&mut self, ext: &mut [f32; 3], global_point: [f32; 3]) {
        ext[0] = ext[0].abs();
        ext[1] = ext[1].abs();
        ext[2] = ext[2].abs();
        self.extents = *ext;
        let e = self.extents;
        if let Some(g) = &mut self.geom24 {
            if let Some(data) = &mut g.data {
                let corners: [[f32; 3]; 8] = [
                    [-e[0], e[1], e[2]],
                    [e[0], e[1], e[2]],
                    [e[0], -e[1], e[2]],
                    [-e[0], -e[1], e[2]],
                    [-e[0], e[1], -e[2]],
                    [e[0], e[1], -e[2]],
                    [e[0], -e[1], -e[2]],
                    [-e[0], -e[1], -e[2]],
                ];
                for (i, c) in corners.iter().enumerate() {
                    if i < data.vertices.len() {
                        data.vertices[i] = *c;
                    }
                }
                data.mark_log.push(1);
            }
        }
        if let Some(g) = &mut self.geom28 {
            if let Some(data) = &mut g.data {
                let mut c = *ext;
                for comp in c.iter_mut() {
                    if comp.abs() < 0.01 {
                        *comp = 0.01;
                    }
                }
                let count = data.vertex_count as usize;
                for i in 0..count {
                    if i >= data.vertices.len() {
                        break;
                    }
                    let mut v = data.vertices[i];
                    v[0] = if v[0] < 0.0 { -1.0 } else { 1.0 };
                    v[1] = if v[1] < 0.0 { -1.0 } else { 1.0 };
                    v[2] = if v[2] < 0.0 { -1.0 } else { 1.0 };
                    v[0] *= c[0];
                    v[1] *= c[1];
                    v[2] *= c[2];
                    data.vertices[i] = v;
                    data.mark_log.push(1);
                }
            }
        }
        if self.geom2c.is_some() {
            let mut m = ext[0];
            if ext[1] > ext[0] && ext[1] > ext[2] {
                m = ext[1];
            }
            if ext[2] > ext[1] && ext[2] > ext[0] {
                m = ext[2];
            }
            if let Some(g) = &mut self.geom24 {
                if let Some(data) = &mut g.data {
                    data.bound_center = global_point;
                    data.bound_radius = m;
                }
            }
            if let Some(g) = &mut self.geom2c {
                g.propagate_log.push([false; 5]);
            }
            if let Some(g) = &mut self.geom24 {
                g.refresh_count += 1;
            }
            if let Some(g) = &mut self.geom2c {
                g.update_count += 1;
            }
        }
    }
}

impl Default for BoxObj {
    fn default() -> Self {
        Self::new()
    }
}

// ---- 0x00471020: entry release / child traversal ----

/// Manager entry: the +0x34 key list and the +0xa0 child array.
pub struct MgrEntry {
    /// Key list (object ids, in list order).
    pub nodes: Vec<usize>,
    /// Child objects.
    pub children: Vec<ObjT>,
}

/// Object stub.
pub struct ObjT {
    /// Identity token.
    pub id: usize,
    /// Kind seam result (the +0x1c virtual).
    pub kind: i32,
    /// Field at +0xbc.
    pub flag_bc: i32,
    /// Entry from the entry seam (the +0x0c virtual).
    pub entry: Option<MgrEntry>,
}

/// Manager stub: the table from the lookup seam plus removal log.
pub struct Mgr {
    /// Table entry.
    pub table: Option<MgrEntry>,
    /// Recorded remove seam calls (key tokens).
    pub remove_log: Vec<usize>,
}

/// Owner holding the manager.
pub struct OwnerT {
    /// Manager at +0x10.
    pub mgr: Mgr,
}

impl OwnerT {
    /// 0x00471020: with a nonzero kind: when the +0xbc field is zero or
    /// the table list is empty, return; walk the table list and, on the
    /// first key equal to the object, call the remove seam and return.
    /// With kind zero: take the object's entry (seam field); when
    /// absent return; recurse over all its children in order.
    pub fn release(&mut self, obj: &ObjT, key: usize) {
        if self.mgr.table.is_none() {
            return;
        }
        if obj.kind != 0 {
            if obj.flag_bc == 0 {
                return;
            }
            let found = {
                let nodes = &self.mgr.table.as_ref().unwrap().nodes;
                if nodes.is_empty() {
                    return;
                }
                nodes.iter().any(|k| *k == obj.id)
            };
            if found {
                self.mgr.remove_log.push(key);
            }
            return;
        }
        let entry = match &obj.entry {
            Some(e) => e,
            None => return,
        };
        let count = entry.children.len();
        for i in 0..count {
            let child = &entry.children[i];
            self.release(child, key);
        }
    }
}
