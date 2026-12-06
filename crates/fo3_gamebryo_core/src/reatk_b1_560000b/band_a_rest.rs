// 00568260: resolve both handles via seams; pick keys by equality with the
// two targets (first handle wins ties, in canon ternary order); find node
// seam; if node: dispatch flag ? direct seam : virtual seam; on result copy
// 4 header fields, then rotation: if child kind==1 and sub-object present
// copy its 4 floats and optionally compute the masked/looked-up field
// (index != -1 -> seam value, else raw & 0x1f); else zero rotation. Copy
// rotation into result. Returns node presence.
pub struct LookupOut { pub header: [u32; 4], pub rotation: [f32; 4], pub extra: u32 }
pub fn lookup_00568260(va: u32, vb: u32, p2: u32, p3: u32, flag: bool,
    has_node: bool, has_result: bool, header: [u32; 4],
    child_kind: u8, sub_rotation: Option<[f32; 4]>, sub_has_obj: bool,
    index: i32, seam_value: u32, raw_masked: u32,
    log: &mut Vec<&'static str>) -> Option<LookupOut> {
    let _k1 = if va == p2 { 1 } else if vb == p2 { 2 } else { 0 };
    let _k2 = if va == p3 { 1 } else if vb == p3 { 2 } else { 0 };
    log.push("find_node");
    if !has_node { return None; }
    log.push(if flag { "direct_call" } else { "virtual_call" });
    if !has_result { return Some(LookupOut { header, rotation: [0.0; 4], extra: 0 }); }
    let (rotation, extra) = if child_kind == 1 {
        if let Some(rot) = sub_rotation {
            let ex = if sub_has_obj {
                if index != -1 { seam_value } else { raw_masked & 0x1f }
            } else { 0 };
            (rot, ex)
        } else { ([0.0; 4], 0) }
    } else { ([0.0; 4], 0) };
    Some(LookupOut { header, rotation, extra })
}
// 0056a4d0: amount=fabs; below epsilon seam -> return. Two symmetric sides:
// for each side whose ref is live, not flagged, and the other ref not
// flagged: scale = opposite effect scale (0 -> 10000), adjusted seam; if
// >0 push entry {source: opposite effect id-or-0, value: scale, owner:
// opposite ref handle-or-0}.
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct Entry56 { pub source: u32, pub value: f32, pub owner: u32 }
#[derive(Clone, Copy)]
pub struct RefInfo { pub live: bool, pub flagged: bool, pub handle: u32 }
pub fn effects_0056a4d0(amount: f32, eps: f32, first_scale: f32, second_scale: f32,
    first_id: Option<u32>, second_id: Option<u32>,
    target: Option<RefInfo>, other: Option<RefInfo>,
    adjust: &dyn Fn(f32, f32) -> f32, out: &mut Vec<Entry56>) {
    let amount = amount.abs();
    if amount < eps { return; }
    if let Some(t) = target {
        if t.live && !t.flagged && other.map_or(true, |o| !o.flagged) {
            let mut scale = second_scale; if scale == 0.0 { scale = 10000.0; }
            scale = adjust(scale, amount);
            if scale > 0.0 { out.push(Entry56 { source: first_id.unwrap_or(0), value: scale, owner: other.map_or(0, |o| o.handle) }); }
        }
    }
    if let Some(o) = other {
        if o.live && !o.flagged && target.map_or(true, |t| !t.flagged) {
            let mut scale = first_scale; if scale == 0.0 { scale = 10000.0; }
            scale = adjust(scale, amount);
            if scale > 0.0 { out.push(Entry56 { source: second_id.unwrap_or(0), value: scale, owner: target.map_or(0, |t| t.handle) }); }
        }
    }
}
// 005737a0: walk list with next captured first. Items without a 3D object:
// release seam, remove, free seam. Else remove-condition = no target, or
// object==target, or item-target==target; with height check: height =
// target z * conv seam; remove = aabb_min_z > height (overwrites). On
// remove: release unless keep, remove, free.
pub struct PurgeItem { pub has_3d: bool, pub object: u32, pub item_target: u32, pub aabb_min_z: f32 }
pub fn purge_005737a0(items: &[PurgeItem], target: Option<u32>, check_height: bool,
    keep: bool, target_z: f32, conv: f32, log: &mut Vec<String>) -> Vec<usize> {
    let mut kept = Vec::new();
    for (i, it) in items.iter().enumerate() {
        if !it.has_3d {
            if !keep { /* canon releases unconditionally on this branch */ }
            log.push(format!("release_{i}")); log.push(format!("remove_{i}")); log.push(format!("free_{i}"));
            continue;
        }
        let mut remove = match target { None => true, Some(t) => it.object == t || it.item_target == t };
        if check_height {
            let height = target_z * conv;
            remove = it.aabb_min_z > height;
        }
        if remove {
            if !keep { log.push(format!("release_{i}")); }
            log.push(format!("remove_{i}")); log.push(format!("free_{i}"));
        } else { kept.push(i); }
    }
    kept
}
