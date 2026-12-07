//! g1h: 00559110 (eye swap), 00558640 (head attach), 0055ac50 (head packet).
use crate::common::*;

#[derive(Default, Clone)]
pub struct EyeSwapIn {
    pub face_node: bool,
    pub children: Vec<(String, bool)>,
    pub swap_texture: Option<String>,
    pub texture_loaded: bool,
    pub states: (bool, bool),
    pub shade_kinds: (Option<i32>, Option<i32>),
    pub has_prop5: (bool, bool),
    pub by_name: (bool, bool),
}

#[derive(PartialEq, Debug)]
pub enum EyeOutcome {
    NoNode,
    NoPair,
    NoTexture,
    FastPath,
    NewProperty,
}

pub fn eye_swap(inp: &EyeSwapIn) -> (Trace, EyeOutcome) {
    let mut t = Vec::new();
    if !inp.face_node {
        return (t, EyeOutcome::NoNode);
    }
    let mut left = false;
    let mut right = false;
    // Canon assigns the IsGeometry() result on EVERY name match, so a later
    // same-named non-geometry child clears the eye pointer (last match wins).
    for (name, is_geo) in &inp.children {
        if name == "FaceGenEyeLeft" {
            left = *is_geo;
        }
        if name == "FaceGenEyeRight" {
            right = *is_geo;
        }
    }
    if left && right {
        let path = match &inp.swap_texture {
            Some(tex) => format!("Data\\Textures\\{}", tex),
            None => "Data\\Textures\\Characters\\Eyes\\EyeDefault.dds".to_string(),
        };
        ev(&mut t, format!("texture:{}", path));
        if inp.texture_loaded {
            let lighting = |k: Option<i32>| matches!(k, Some(v) if (7..=11).contains(&v));
            if inp.states.0 && inp.states.1 && lighting(inp.shade_kinds.0) && lighting(inp.shade_kinds.1) {
                ev(&mut t, "set-tex:both".into());
                return (t, EyeOutcome::FastPath);
            }
            ev(&mut t, "property:new".into());
            for (i, has) in [inp.has_prop5.0, inp.has_prop5.1].iter().enumerate() {
                if *has {
                    ev(&mut t, format!("property:remove5:{}", i));
                }
                ev(&mut t, format!("property:attach:{}", i));
            }
            // Canon does NOT return here: it falls through to the
            // hide-by-name section below.
            if inp.by_name.0 {
                ev(&mut t, "hide:left".into());
            }
            if inp.by_name.1 {
                ev(&mut t, "hide:right".into());
            }
            return (t, EyeOutcome::NewProperty);
        }
        // texture missing: fall through to hide-by-name
        if inp.by_name.0 {
            ev(&mut t, "hide:left".into());
        }
        if inp.by_name.1 {
            ev(&mut t, "hide:right".into());
        }
        return (t, EyeOutcome::NoTexture);
    }
    if inp.by_name.0 {
        ev(&mut t, "hide:left".into());
    }
    if inp.by_name.1 {
        ev(&mut t, "hide:right".into());
    }
    (t, EyeOutcome::NoPair)
}

// ---------------- 00558640 ----------------

#[derive(Default, Clone)]
pub struct ModelIn {
    pub refcount: u32,
    pub children: Vec<ChildIn>,
}

#[derive(Default, Clone)]
pub struct ChildIn {
    /// false models a null child slot (skipped by the child loops)
    pub present: bool,
    pub is_geometry: bool,
    /// skin-clone holder result is non-null (set-skin / set-partition run)
    pub skin_clone_ok: bool,
    /// bone block, first gate word: the child's bone node pointer is set
    pub has_bone_data: bool,
    /// bone block, second gate word: the bone node's count word is non-zero
    pub bone_gate_word: bool,
    pub bone_target_ok: bool,
    pub target_geometry_ok: bool,
    pub target_skin_data_ok: bool,
    /// bone count and bone values taken from the TARGET's skin data
    pub bone_count: u32,
    pub bone_values: Vec<u32>,
    pub partition_clone_ok: bool,
}

#[derive(Default, Clone)]
pub struct HeadAttachIn {
    pub gate: bool,
    pub input_present: bool,
    pub global_present: bool,
    pub owner_is_player: bool,
    pub player_gate_blocks: bool,
    pub source_root: bool,
    pub skeleton: bool,
    pub check_a: bool,
    pub check_b: bool,
    pub model_a: Option<ModelIn>,
    pub model_b: Option<ModelIn>,
    /// the owner's race pointer is set (generation gate, third conjunct)
    pub race_present: bool,
    /// generation results: each generated root may independently be null
    pub gen_first: bool,
    pub gen_second: bool,
    pub owner_scale: f32,
    pub has_controller_first: bool,
    pub has_controller_second: bool,
    /// controller-clone results are null (clone call still happens)
    pub first_controller_clone_null: bool,
    pub second_controller_clone_null: bool,
}

pub fn head_attach(inp: &HeadAttachIn) -> (Trace, bool) {
    let mut t = Vec::new();
    if !(inp.gate && inp.input_present && inp.global_present) {
        return (t, false);
    }
    if inp.owner_is_player && inp.player_gate_blocks {
        return (t, false);
    }
    if !(inp.source_root && inp.skeleton) {
        return (t, false);
    }
    let mut attached = false;
    if !inp.check_a && !inp.check_b {
        let mut first = false;
        let mut second = false;
        let mut cloned_controller = false;
        if let Some(m) = &inp.model_a {
            // The first model's use/clone decision is made from the
            // SECOND model's refcount (and its presence), not its own:
            // use as-is only when model B exists with refcount <= 1.
            let cloned = !matches!(&inp.model_b, Some(b) if b.refcount <= 1);
            if cloned {
                ev(&mut t, "clone:first".into());
            } else {
                ev(&mut t, "use:first".into());
            }
            for (i, ch) in m.children.iter().enumerate() {
                if !ch.present || !ch.is_geometry || !cloned {
                    continue;
                }
                // Skin instance is cloned into the shared first-skin
                // holder; set-skin runs only when the holder is non-null.
                ev(&mut t, format!("skin:clone:first:{}", i));
                if ch.skin_clone_ok {
                    ev(&mut t, format!("skin:rebind:first:{}", i));
                }
            }
            if cloned {
                ev(&mut t, "clone:controller".into());
                cloned_controller = !inp.first_controller_clone_null;
                if cloned_controller {
                    ev(&mut t, "controller:set:first".into());
                }
            }
            first = true;
        }
        if let Some(m) = &inp.model_b {
            // The second model's decision uses its OWN refcount.
            let cloned = m.refcount > 1;
            if cloned {
                ev(&mut t, "clone:second".into());
            } else {
                ev(&mut t, "use:second".into());
            }
            for (i, ch) in m.children.iter().enumerate() {
                if !ch.present || !ch.is_geometry {
                    continue;
                }
                // (a) Skin rebind, only when cloned. It reuses the FIRST
                // skin holder (the same smart pointer as the first loop),
                // not the second one.
                if cloned {
                    ev(&mut t, format!("skin:clone:second:{}:first-holder", i));
                    if ch.skin_clone_ok {
                        ev(&mut t, format!("skin:rebind:second:{}", i));
                    }
                }
                // (b) Bone-copy block: two-stage gate (bone node present
                // AND its count word non-zero).
                if ch.has_bone_data && ch.bone_gate_word {
                    if ch.bone_target_ok && ch.target_geometry_ok && ch.target_skin_data_ok {
                        // Count and bone values come from the TARGET's
                        // skin data; bones are set in ascending order.
                        for b in 0..ch.bone_count {
                            let v = ch.bone_values.get(b as usize).copied().unwrap_or(b);
                            ev(&mut t, format!("bones:set:{}:{}", b, v));
                        }
                    } else {
                        ev(&mut t, "warn:bone-skinning".into());
                    }
                    // Partition rebind runs inside the same gate whether
                    // the bone copy succeeded or failed, through the
                    // SECOND skin holder, onto the bone node.
                    ev(&mut t, format!("skin:partition-clone:{}", i));
                    if ch.partition_clone_ok {
                        ev(&mut t, format!("skin:partition:{}", i));
                    }
                }
            }
            if cloned {
                if cloned_controller {
                    // Shared with the first model, unconditionally set.
                    ev(&mut t, "controller:second:shared".into());
                } else if !inp.second_controller_clone_null {
                    ev(&mut t, "controller:second:own".into());
                }
            }
            second = true;
        }
        if inp.model_a.is_none() && inp.model_b.is_none() && inp.race_present {
            ev(&mut t, "generate:models".into());
            // The race partition value is stored, and the generated
            // roots are written back as the cached models. Each
            // generated root may independently be null.
            ev(&mut t, "generate:race-partition".into());
            ev(&mut t, "generate:cache".into());
            first = inp.gen_first;
            second = inp.gen_second;
        }
        if !first && !second {
            ev(&mut t, "warn:no-roots".into());
        }
        if first {
            if inp.has_controller_first && inp.owner_scale <= 0.0 {
                ev(&mut t, "controller:activate".into());
            }
            ev(&mut t, "attach:first".into());
            attached = true;
        }
        if second {
            ev(&mut t, format!("attach:second:flags:{}", !first));
            ev(&mut t, "attach:second".into());
            attached = true;
        }
        if inp.has_controller_first || (first == false && inp.has_controller_second) || inp.has_controller_second {
            if inp.has_controller_first || inp.has_controller_second {
                ev(&mut t, "controller:play".into());
            }
        }
    } else {
        ev(&mut t, "warn:check-failed".into());
    }
    ev(&mut t, "update:skeleton".into());
    (t, attached)
}

// ---------------- 0055ac50 ----------------

#[derive(Default, Clone)]
pub struct ChildScan {
    pub has_node: bool,
    pub key_name: Option<String>,
    pub attach_ok: bool,
}

#[derive(Default)]
pub struct HeadPacketIn {
    pub object_present: bool,
    pub global_present: bool,
    pub node_found: bool,
    pub current_present: bool,
    pub current_ready: bool,
    pub children: Vec<ChildScan>,
    pub pattern: String,
    pub references_present: bool,
    pub packet_flags: u32,
    pub ref_flags_present: bool,
    pub ref_flags_empty: bool,
    pub ref_flags_value: u32,
    pub global_flag: bool,
}

pub fn head_packet(inp: &HeadPacketIn) -> (Trace, bool) {
    let mut t = Vec::new();
    if !inp.object_present || !inp.global_present {
        return (t, false);
    }
    if !inp.node_found || !inp.current_present {
        return (t, false);
    }
    let mut ready = inp.current_ready;
    if !ready {
        for ch in &inp.children {
            if !ch.has_node {
                continue;
            }
            if let Some(name) = &ch.key_name {
                if name.len() >= 4
                    && name[..4].eq_ignore_ascii_case(&inp.pattern[..inp.pattern.len().min(4)])
                {
                    if ch.attach_ok {
                        ev(&mut t, "attach:ready".into());
                        ready = true;
                        break;
                    }
                }
            }
        }
    }
    if inp.references_present {
        let mut flags = inp.packet_flags;
        if flags == 0 && inp.ref_flags_present && !inp.ref_flags_empty {
            flags = inp.ref_flags_value;
        }
        ev(&mut t, format!("packet:flags:{}", flags));
        for k in 0..8 {
            ev(&mut t, format!("packet:add:{}", k));
            if inp.global_flag {
                ev(&mut t, format!("packet:node:{}", k));
            }
        }
        ev(&mut t, format!("packet:enabled:{}", inp.global_flag));
        ev(&mut t, "packet:apply:prev".into());
        ev(&mut t, "packet:apply:current".into());
    }
    (t, ready)
}
