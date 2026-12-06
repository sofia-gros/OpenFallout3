//! Group 8 drafts: form save, value resolution chain, active toggle,
//! multibound fixup.

const SAVE_TAGS: [u32; 8] = [
    0x4d414e44, 0x4d414e43, 0x4d414e41, 0x4d414e42,
    0x4d414e45, 0x4d414e47, 0x4d414e4a, 0x4d414e4b,
];

/// 0x004ff5a0: write a form out in tag order. With the global flag set,
/// stage blocks and each pair are byte-swapped around their writes
/// (pairs end up restored, stages are swapped twice).
pub fn save_form(
    count: i32,
    swap_flag: bool,
    pairs: &mut [(u32, u32)],
    log: &mut Vec<String>,
) {
    log.push("init".to_string());
    log.push("comp".to_string());
    for i in 0..count {
        log.push(format!("entry:{:x}", SAVE_TAGS[i as usize]));
    }
    log.push("model:4c444f4d:54444f4d".to_string());
    log.push(format!("write_int:4d414e4c:{}", count));
    log.push("write:4d414e4f:4".to_string());
    log.push("write:4d414e50:16".to_string());
    log.push("write:304d414e:40".to_string());
    log.push("write:4d414e46:6".to_string());
    if swap_flag {
        for i in 0..2 {
            log.push(format!("stage_swap:{}", i));
        }
    }
    log.push("write:4d414e49:304".to_string());
    if swap_flag {
        for i in 0..2 {
            log.push(format!("stage_swap:{}", i));
        }
    }
    log.push("write:41544144:15".to_string());
    for pair in pairs.iter_mut() {
        if swap_flag {
            *pair = (pair.0.swap_bytes(), pair.1.swap_bytes());
        }
        log.push("write_pair:4d414e53:8".to_string());
        if swap_flag {
            *pair = (pair.0.swap_bytes(), pair.1.swap_bytes());
        }
    }
    log.push("finish".to_string());
}

#[derive(Clone, Copy)]
pub struct NodeChain {
    pub next_inner: i32,
}

#[derive(Clone, Copy)]
pub struct TargetField {
    pub token: i32,
    pub field18: i32,
}

pub struct ResolveInput {
    pub inner: i32,
    pub is_player: bool,
    pub node: Option<NodeChain>,
    pub base_type: Option<u8>,
    pub target: Option<TargetField>,
    pub action: Option<i32>,
}

/// 0x004f26c0: resolution chain: inner value, linked node's inner value,
/// base-type gates (0x27 / 0x1c / 0x15 stop the chain), target field,
/// then the action value. A null base form is dereferenced by the canon
/// body between the gates (undefined behaviour); here it falls through.
pub fn resolve_value(inp: &ResolveInput, global_target: i32) -> i32 {
    let mut result = inp.inner;
    if inp.is_player || result != 0 {
        return result;
    }
    if let Some(node) = &inp.node {
        result = node.next_inner;
        if result != 0 {
            return result;
        }
    }
    if let Some(t) = inp.base_type {
        if t == 0x27 {
            return result;
        }
        if t == 0x1c || t == 0x15 {
            return result;
        }
    }
    if let Some(target) = &inp.target {
        if target.token != global_target {
            result = target.field18;
            if result != 0 {
                return result;
            }
        }
    }
    if let Some(action) = inp.action {
        result = action;
    }
    result
}

#[derive(Clone, Copy, PartialEq)]
pub enum TargetKind {
    K1654,
    K1658,
    Other,
}

pub struct FacInput {
    pub vf15c: bool,
    pub target_kind: TargetKind,
    pub target_type: u8,
    pub check: bool,
}

/// 0x004fac30: argument-driven activation toggle with the goto-shaped
/// control flow flattened in canon order.
pub fn set_active(inp: &FacInput, argument: i32, log: &mut Vec<String>) {
    let mut to_tail = false;
    if inp.vf15c {
        if argument != 0 {
            log.push("call54d0".to_string());
            to_tail = true;
        } else {
            log.push("call6430".to_string());
        }
    } else if argument != 0 {
        to_tail = true;
    }
    if !to_tail {
        if inp.target_type == 0x1c {
            log.push("call6780".to_string());
        }
        match inp.target_kind {
            TargetKind::K1654 => log.push("sub21110:0".to_string()),
            TargetKind::K1658 => log.push("sub2020:0".to_string()),
            TargetKind::Other => {}
        }
    }
    if inp.check {
        log.push("g_call".to_string());
        log.push(format!("call_f8e00:{}", argument));
    } else {
        log.push("vf1c0".to_string());
        log.push(format!("call_f8e00:{}", argument));
    }
}

#[derive(Clone, Copy, PartialEq)]
pub enum ShapeKind {
    Aabb,
    Obb,
    None,
}

pub struct AvNode {
    pub is_kind: bool,
    pub angle: f32,
    pub shape: ShapeKind,
    pub single_child_center: Option<(f32, f32, f32)>,
    pub translate: (f32, f32, f32),
    pub scale: f32,
    pub extents: (f32, f32, f32),
    pub is_node: bool,
    pub children: Vec<Option<AvNode>>,
}

/// 0x004f01b0: give rotated multibound nodes an oriented box, re-centre and
/// rescale the bound, then recurse into node children (first true wins).
/// Angle constants and tolerances are the canon ones.
pub fn fix_bounds(node: &mut AvNode, log: &mut Vec<String>) -> bool {
    let mut found = false;
    if node.is_kind {
        let mut angle = node.angle;
        let mut rotated = angle.abs() > 1e-5f32;
        let mut extents = node.extents;
        let mut shape = node.shape;
        if rotated {
            if angle < 0.0 {
                angle += 6.2831854820251465f32;
            }
            if (angle - 1.5707963705062866f32).abs() < 1e-5f32
                || (angle - 4.71238899230957f32).abs() < 9.999999747378752e-06f32
            {
                extents = (extents.1, extents.0, extents.2);
                rotated = false;
            }
            if (angle - 6.2831854820251465f32).abs() < 0.0001f32 {
                rotated = false;
            }
        }
        if rotated {
            shape = ShapeKind::Obb;
            log.push("create_obb".to_string());
        }
        let center = match node.single_child_center {
            Some(c) => c,
            None => node.translate,
        };
        log.push(format!("set_center:{}:{}:{}", center.0, center.1, center.2));
        extents = (
            extents.0 * node.scale,
            extents.1 * node.scale,
            extents.2 * node.scale,
        );
        match shape {
            ShapeKind::Aabb => {
                log.push(format!("aabb_extents:{}:{}:{}", extents.0, extents.1, extents.2));
            }
            ShapeKind::Obb => {
                log.push(format!("obb_extents:{}:{}:{}", extents.0, extents.1, extents.2));
            }
            ShapeKind::None => {}
        }
        log.push("update_bound".to_string());
        found = true;
    }
    if node.is_node {
        for child in node.children.iter_mut().flatten() {
            if fix_bounds(child, log) {
                return true;
            }
        }
    }
    found
}
