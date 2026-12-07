//! Tree-model and wind drafts. Seams model callees/globals; order preserved.

// ---------- 0059ed00 ----------
// Canon: EnterCriticalSection; AutoMemContext(31). Guard: if !model ||
// !model.runtime || model.initialized==2 || self.initialized -> leave, false.
// runtime = model.runtime.clone_runtime(); if null -> leave, false.
// source=model; initialized=2; copy unk2c,30,34,20, then unk3c,40,48,4c
// (unk44 is NOT copied). Collision: if present, TreeCloneProcess(1.0) clone,
// else null. Branch section: count=branch_count(self); if count>0 && model
// branchGeometry && branchNodes: allocate both arrays; per index copy geometry
// pointer, clone node or null. Leaf section likewise with leaf count.
// Billboard: if present, set global treeCloneActive=true, clone, =false.
// LeaveCriticalSection; return true.
pub struct TreeModelIn {
    pub present: bool,
    pub has_runtime: bool,
    pub initialized: i32,
    pub clone_runtime_ok: bool,
    pub fields: [i32; 4], // 2c,30,34,20 in canon copy order grouping
    pub scalars: [f32; 3], // 3c is f32 modelled in fields2 below
    pub unk3c: f32,
    pub unk40: u32,
    pub unk48: f32,
    pub unk4c: f32,
    pub has_collision: bool,
    pub branch_count: u16,
    pub branch_geom_present: bool,
    pub branch_nodes_present: bool,
    pub branch_nodes: Vec<bool>,
    pub leaf_count: u16,
    pub leaf_geom_present: bool,
    pub leaf_nodes_present: bool,
    pub leaf_nodes: Vec<bool>,
    pub has_billboard: bool,
}
pub struct TreeModelOut {
    pub ok: bool,
    pub initialized: i32,
    pub log: Vec<&'static str>,
    pub branch_cloned: Vec<bool>,
    pub leaf_cloned: Vec<bool>,
}
pub fn tree_model_init(self_initialized: i32, m: &TreeModelIn) -> TreeModelOut {
    let mut log = vec!["enter_cs", "memctx31"];
    let mut out = TreeModelOut { ok: false, initialized: self_initialized, log: vec![], branch_cloned: vec![], leaf_cloned: vec![] };
    if !m.present || !m.has_runtime || m.initialized == 2 || self_initialized != 0 {
        log.push("leave_cs");
        out.log = log;
        return out;
    }
    log.push("clone_runtime");
    if !m.clone_runtime_ok {
        log.push("leave_cs");
        out.log = log;
        return out;
    }
    log.push("source_set");
    out.initialized = 2;
    log.push("copy_fields");
    if m.has_collision {
        log.push("clone_collision_scale1");
    } else {
        log.push("collision_null");
    }
    if m.branch_count > 0 && m.branch_geom_present && m.branch_nodes_present {
        log.push("alloc_branch");
        out.branch_cloned = m.branch_nodes.clone();
    }
    if m.leaf_count > 0 && m.leaf_geom_present && m.leaf_nodes_present {
        log.push("alloc_leaf");
        out.leaf_cloned = m.leaf_nodes.clone();
    }
    if m.has_billboard {
        log.push("clone_active_true");
        log.push("clone_billboard");
        log.push("clone_active_false");
    }
    log.push("leave_cs");
    out.ok = true;
    out.log = log;
    out
}

// ---------- 0059f1b0 ----------
// Canon: guard object (smart ptr) held; if !tree || !unk0c || unk08==2 return.
// Three global-or-tree values with range fallback:
//  v0: global; if <0 or >1 use tree.GetFloat0; if 0<=v<=1 call set0(v)
//  v1: global; if <0 or >1 use tree.GetFloat1; if in [0,1] call set1(v)
//  scale: global; if <0 use tree.GetScale; if >=0 store unk3c=scale
// Angles: if angle<0||>90||high<0||>90||high<angle reload both from tree;
//  if then angle in [0,90], high in [0,90], angle<=high: setAngle, setHigh.
// Context(30). If !branch: fetch texture info, path = prefix + info.path,
//  rewrite last 3 chars to "dds", build normal path, create texture set,
//  SetTexture(0,path), SetTexture(1,normal).
// If !leaf and tree.model has flag: path = prefix2 + model string, load leaf.
// If !extra: tree.build_normal(normal) [note: reuses `normal` buffer], create
//  texture set, SetTexture(0,normal).
pub struct TreeParamsIn {
    pub tree_present: bool,
    pub has_target: bool,
    pub state: i32,
    pub g0: f32,
    pub tree_f0: f32,
    pub g1: f32,
    pub tree_f1: f32,
    pub g_scale: f32,
    pub tree_scale: f32,
    pub g_angle: f32,
    pub g_high: f32,
    pub tree_angle: f32,
    pub tree_high: f32,
    pub has_branch: bool,
    pub info_path: String,
    pub has_leaf: bool,
    pub model_flag: bool,
    pub model_string: String,
    pub has_extra: bool,
}
pub struct TreeParamsOut {
    pub log: Vec<String>,
    pub unk3c: Option<f32>,
    pub branch_path: Option<String>,
}
pub fn tree_params_apply(i: &TreeParamsIn) -> TreeParamsOut {
    let mut log: Vec<String> = Vec::new();
    let mut out = TreeParamsOut { log: vec![], unk3c: None, branch_path: None };
    if !i.tree_present || !i.has_target || i.state == 2 {
        return out;
    }
    let mut v = i.g0;
    if v < 0.0 || v > 1.0 { v = i.tree_f0; }
    if (0.0..=1.0).contains(&v) { log.push(format!("set0:{v}")); }
    let mut v = i.g1;
    if v < 0.0 || v > 1.0 { v = i.tree_f1; }
    if (0.0..=1.0).contains(&v) { log.push(format!("set1:{v}")); }
    let mut s = i.g_scale;
    if s < 0.0 { s = i.tree_scale; }
    if s >= 0.0 { out.unk3c = Some(s); log.push(format!("store_scale:{s}")); }
    let (mut a, mut h) = (i.g_angle, i.g_high);
    if a < 0.0 || a > 90.0 || h < 0.0 || h > 90.0 || h < a { a = i.tree_angle; h = i.tree_high; }
    if (0.0..=90.0).contains(&a) && (0.0..=90.0).contains(&h) && a <= h {
        log.push(format!("set_angle:{a}"));
        log.push(format!("set_high:{h}"));
    }
    log.push("context30".into());
    let mut normal = String::new();
    if !i.has_branch {
        let mut path = format!("PREFIX:{}", i.info_path);
        let n = path.len();
        path.replace_range(n - 3.., "dds");
        normal = format!("NORMAL:{path}");
        out.branch_path = Some(path.clone());
        log.push(format!("branch_tex0:{path}"));
        log.push(format!("branch_tex1:{normal}"));
    }
    if !i.has_leaf && i.model_flag {
        log.push(format!("load_leaf:PREFIX2:{}", i.model_string));
    }
    if !i.has_extra {
        log.push("build_normal".into());
        log.push(format!("extra_tex0:{normal}"));
    }
    out.log = log;
    out
}

// ---------- 00599b10 ----------
// Canon: if !map return. For each child i<count: skip null child, null
// geometry, null skin or null skin-data, null bones or boneCount==0.
// For each bone j: found = map lookup by bone name; if found SetBone(j,found);
// else if warn, log-format global format string with the bone name.
// After the bone loop (per qualifying geometry): SetRootParent(this).
pub struct BoneRemapIn {
    pub map_present: bool,
    pub warn: bool,
    /// per child: None = null child; Some(None) = no geometry/skin;
    /// Some(Some(names)) = bone names; map lookup result per name precomputed.
    pub children: Vec<Option<Option<Vec<(String, bool)>>>>,
}
pub fn bone_remap(i: &BoneRemapIn) -> Vec<String> {
    let mut log = Vec::new();
    if !i.map_present { return log; }
    for child in &i.children {
        let bones = match child { None => continue, Some(None) => continue, Some(Some(b)) => b };
        if bones.is_empty() { continue; }
        for (j, (name, found)) in bones.iter().enumerate() {
            if *found { log.push(format!("set_bone:{j}")); }
            else if i.warn { log.push(format!("warn:{name}")); }
        }
        log.push("set_root_parent".into());
    }
    log
}

// ---------- 0059bd60 ----------
// Canon: if !skip: global_time += global_step; call advance(time).
// If transform: scratch position=pos; diag=(axisX,axisY,axisZ);
//  reversed = diag * -1.0 (SetScaled); basis copies reversed; call
//  apply(position, basis).
// If !skip: if manager && environment: interior ? wave.magnitude=0 :
//  wave.magnitude = environment.magnitude. Then if global params object &&
//  environment coords present: pos=coords.pos; (two GetWaveState calls in
//  canon), params.updates++, params.pos=pos. Then wave update call.
// Finally (always): out1 = (float)global_int; out2 = clamp(global_f, 0, 1).
pub struct WindIn {
    pub skip: bool,
    pub time_acc: f32,
    pub time_step: f32,
    pub transform: Option<([f32; 3], [f32; 3])>,
    pub manager_present: bool,
    pub env_present: bool,
    pub interior: bool,
    pub env_magnitude: f32,
    pub params_present: bool,
    pub coords: Option<[f32; 3]>,
    pub updates: u32,
    pub global_int: i32,
    pub global_f: f32,
}
pub struct WindOut {
    pub log: Vec<&'static str>,
    pub time_acc: f32,
    pub wave_magnitude: Option<f32>,
    pub params_pos: Option<[f32; 3]>,
    pub updates: u32,
    pub out1: f32,
    pub out2: f32,
    pub basis: Option<[f32; 3]>,
}
pub fn wind_tick(i: &WindIn) -> WindOut {
    let mut log = Vec::new();
    let mut time_acc = i.time_acc;
    if !i.skip { time_acc = i.time_step + time_acc; log.push("advance_time"); }
    let mut basis = None;
    if let Some((pos, diag)) = i.transform {
        let rev = [-diag[0], -diag[1], -diag[2]];
        basis = Some(rev);
        let _ = pos;
        log.push("apply_transform");
    }
    let mut wave_magnitude = None;
    let mut params_pos = None;
    let mut updates = i.updates;
    if !i.skip {
        if i.manager_present && i.env_present {
            wave_magnitude = Some(if i.interior { 0.0 } else { i.env_magnitude });
            if i.params_present {
                if let Some(c) = i.coords {
                    updates += 1;
                    params_pos = Some(c);
                }
            }
        }
        log.push("wave_update");
    }
    WindOut {
        log, time_acc, wave_magnitude, params_pos, updates,
        out1: i.global_int as f32,
        out2: if i.global_f >= 0.0 { if i.global_f <= 1.0 { i.global_f } else { 1.0 } } else { 0.0 },
        basis,
    }
}
