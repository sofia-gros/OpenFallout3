// 0056a790 contact listener (see MAPPING): status nonzero -> return.
// scaled = fabs(speed * conv). Root-walk both bodies (precomputed depths).
// Impact block only when scaled >= threshold seam and >= 5.0. Filter logic:
// same high bits -> A-check returns; differing -> A-check with 0x1100 group
// on A, else B-check with 0x1100 on B. Position scaled per component.
// Friction table seam or 0.3. Sounds, materials (type==1 only), combined.
// Always afterwards: owner/userdata/ref resolution and the damage call seam
// with the RAW speed (not scaled), then actor-state-3 notify seams.
pub struct ContactOut { pub impact: bool, pub scaled: f32, pub combined: u32, pub friction: f32 }
pub fn contact_0056a790(status: u8, speed: f32, conv: f32, threshold: f32,
    same_group: bool, a_check: bool, b_check: bool, a_group1100: bool, b_group1100: bool,
    material: Option<usize>, friction_table: &[f32], sound_a: u32, sound_b: u32,
    a_type1: bool, b_type1: bool, log: &mut Vec<String>) -> ContactOut {
    let mut out = ContactOut { impact: false, scaled: 0.0, combined: 0, friction: 0.0 };
    if status != 0 { return out; }
    let scaled = (speed * conv).abs();
    out.scaled = scaled;
    if scaled >= threshold && scaled >= 5.0 {
        let blocked = if same_group { a_check } else if a_check { a_group1100 } else { b_check && b_group1100 };
        if blocked { log.push("filter_return".into()); }
        else {
            out.impact = true;
            out.friction = match material { Some(i) => friction_table[i], None => 0.3 };
            log.push("position_scaled".into());
            if a_type1 { log.push("material_a".into()); }
            if b_type1 { log.push("material_b".into()); }
            out.combined = (sound_b + 1) * (sound_a + 1);
            log.push(format!("dispatch_combined_{}", out.combined));
        }
    }
    log.push(format!("damage_call_raw_{speed}"));
    log.push("actor_notify_checks".into());
    out
}
// 0056b0a0 world sweep: null world -> return. Per entity: resolve seam;
// model seam; bsx flags seams (8 present, 0x80). Ref present: reset seam if
// needed; branch A (not disabled, no model, (!flag8 || flag128)): attach seam
// if sub present, needs-update clears global counter seam; branch B (not
// disabled): manager remove seam. Type-id match (unk1c seam pair) -> notify
// seam (7,1,0,1). Filter (e.filter & 0x7f)==0x14 with ref and not disabled:
// geometry membership seam -> set flags 6, body flag bit3 manipulation
// (set 8, transform convert seam, set transform, clear 8) when body present
// and bit clear.
pub struct SweepEnt { pub resolved: Option<u32>, pub has_model: bool, pub flag8: bool,
    pub flag128: bool, pub disabled: bool, pub needs_reset: bool, pub needs_update: bool,
    pub has_sub: bool, pub type_match: bool, pub filter: u32, pub geom_member: bool,
    pub body_flag_bit3: bool }
pub fn world_sweep_0056b0a0(entities: &[SweepEnt], counter: &mut u32, log: &mut Vec<String>) {
    for (i, e) in entities.iter().enumerate() {
        let has_ref = e.resolved.is_some();
        if has_ref {
            if e.needs_reset { log.push(format!("reset_{i}")); }
            if !e.disabled && !e.has_model && (!e.flag8 || e.flag128) {
                if e.has_sub { log.push(format!("attach_sub_{i}")); }
                if e.needs_update { *counter = 0; log.push(format!("counter_clear_{i}")); }
            } else if !e.disabled {
                log.push(format!("manager_remove_{i}"));
            }
            if e.type_match { log.push(format!("type_notify_{i}_7_1_0_1")); }
        }
        if (e.filter & 0x7f) == 0x14 && has_ref && !e.disabled && e.geom_member {
            log.push(format!("geom_flags_6_{i}"));
            if !e.body_flag_bit3 { log.push(format!("body_transform_{i}")); }
        }
    }
}
