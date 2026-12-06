// 00569f30: decal caster phantom: filter (layer<<16)|0x27, shape handle or 0,
// identity transform; stored phantom's world object (when present) is named
// "DecalCaster"; finally the register seam is called (0x27, 0x1fe3f637, -697).
pub fn decal_caster_00569f30(layer: u32, shape_ok: bool, world_obj_present: bool,
                             log: &mut Vec<String>) -> u32 {
    let filter = (layer << 16) | 0x27;
    let _shape = if shape_ok { 1 } else { 0 };
    if world_obj_present { log.push("name=DecalCaster".into()); }
    log.push(format!("register:{:#x}:{}:{}", 0x27, 0x1fe3_f637u32, -697));
    filter
}
