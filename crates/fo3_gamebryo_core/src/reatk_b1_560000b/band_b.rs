// Band B drafts.
// 0057cae0 weight core (see MAPPING): returns (weight, alt).
pub fn sound_weight_0057cae0(kind: u8, is_region: bool, blend: f32, begin: f32, end: f32) -> (f32, f32) {
    if kind == 1 {
        let region_w = if blend < begin { 0.0 } else { (blend - begin) / (1.0 - begin) };
        let prev_w = if blend < end { 1.0 - blend / end } else { 0.0 };
        if is_region { (region_w, prev_w) } else { (prev_w, region_w) }
    } else if kind == 3 {
        if is_region {
            let w = if blend < begin { 0.0 } else { (blend - begin) / (1.0 - begin) };
            (w, 1.0 - w)
        } else {
            let w = if blend < end { 1.0 - blend / end } else { 0.0 };
            (w, 1.0 - w)
        }
    } else {
        let w = if is_region { blend } else { 1.0 - blend };
        (w, 1.0 - w)
    }
}
// 0057cae0 sweep: optional rebuild pass when dirty flag set (done sounds of
// kind 3 decrement counter, handle-close seam + delete; others saved to head
// of new list -> reversed order; old-list sounds still in use by form-id are
// kept, others closed/deleted). Then per sound: inactive handle skips;
// matching mode/weather branch applies weight (kind3 random gate seam);
// otherwise stop-if-playing seam, mark done, set dirty.
pub struct Sound { pub id: u32, pub kind: u8, pub done: bool, pub active_handle: bool,
    pub playing: bool, pub is_region_weather: bool, pub form_present_other: bool }
pub fn sweep_sounds_0057cae0(sounds: &mut Vec<Sound>, dirty: &mut bool, counter: &mut u32,
    mode: u8, log: &mut Vec<String>) {
    if *dirty {
        let mut saved: Vec<Sound> = Vec::new();
        let old = std::mem::take(sounds);
        for s in old {
            if s.done {
                if s.kind == 3 { *counter = counter.wrapping_sub(1); }
                log.push(format!("close_delete_{}", s.id));
            } else { saved.insert(0, s); }
        }
        *sounds = saved;
        *dirty = false;
        log.push("rebuild_done".into());
    }
    let mut i = 0;
    while i < sounds.len() {
        let s = &sounds[i];
        if !s.active_handle { i += 1; continue; }
        let matched = (mode == 3 || mode == 2) && s.is_region_weather;
        if matched {
            log.push(format!("apply_weight_{}", s.id));
        } else {
            if s.playing && !s.form_present_other { log.push(format!("stop_{}", s.id)); }
            log.push(format!("set_done_{}", s.id));
            *dirty = true;
        }
        i += 1;
    }
}
// 0057e480: loading -> return (log only). Else precipitation update seam,
// clouds update+dirty seams, four weather lookups in order, reads: fog far,
// chance, blend, loaded flags merged (flags & !8)|(loaded&8), field, sunlight
// (version>=18: 3 reads of 4; else 1 read of 12), fog near, fog power, mode;
// then two reset seams in order.
pub fn load_sky_0057e480(loading: bool, flags: &mut u32, loaded_flags: u32, version: u32,
                         log: &mut Vec<String>) -> bool {
    if loading { return false; }
    log.push("precip_update".into()); log.push("clouds_update".into()); log.push("clouds_dirty".into());
    for n in ["region", "previous", "queued", "override"] { log.push(format!("lookup_{n}")); }
    log.push("read_fog_far".into()); log.push("read_chance".into()); log.push("read_blend".into());
    log.push("read_loaded_flags".into());
    *flags = (*flags & !8u32) | (loaded_flags & 8);
    log.push("read_field110".into());
    if version >= 18 { log.push("read_sun_x4".into()); log.push("read_sun_y4".into()); log.push("read_sun_z4".into()); }
    else { log.push("read_sun_12".into()); }
    log.push("read_fog_near".into()); log.push("read_fog_power".into()); log.push("read_mode".into());
    log.push("reset_fade_0".into()); log.push("refresh".into());
    true
}
// 00571650: guards owner present/enabled/visible/valid else false. Source
// resolved via signed-byte offset seam (precomputed). Kind 1: collect seam
// list; kind 0: direct items. Per item: resolve seam; b = check && body seam
// (short-circuit preserved); a = testA(0) || testB; if (!b || a) and queue
// insert seam succeeds, changed |= notify seam (flags 0x10000000, position
// variant differs by branch: kind1 owner position, kind0 owner field).
// Finally queue flush seam; if pair seam yields a pair: flags = count==1 ?
// 0x20000000 : 0x40000000; lookup seam; free pair seam; if object: changed |=
// notify(field, flags), attach seam.
pub struct CollectItem { pub resolved: Option<bool>, pub check: bool, pub body_ok: bool,
    pub test_a: bool, pub test_b: bool, pub queued: bool, pub notify: bool }
pub fn collect_00571650(owner_ok: bool, kind: u8, items: &[CollectItem],
    pair: Option<(u32, bool, bool)>, log: &mut Vec<String>) -> bool {
    if !owner_ok { return false; }
    let mut changed = false;
    for (i, it) in items.iter().enumerate() {
        let Some(_) = it.resolved else { continue };
        let b = it.check && it.body_ok;
        let a = it.test_a || it.test_b;
        if (!b || a) && it.queued {
            changed |= it.notify;
            log.push(format!("notify_{i}_{}", if kind == 1 { "pos" } else { "field" }));
        }
    }
    log.push("queue_flush".into());
    if let Some((count, has_obj, notify)) = pair {
        let flags = if count == 1 { 0x2000_0000u32 } else { 0x4000_0000 };
        log.push(format!("pair_flags_{flags:08x}"));
        log.push("free_pair".into());
        if has_obj { changed |= notify; log.push("attach".into()); }
    }
    changed
}
// 0057c230: detach old root, replace root (given or new with field=1 and
// flags|=2), root position = global seam value; recreate four subsystems in
// order (other(mode), plain, plain, conditional), create child and attach;
// alpha property configure+attach seam; if seam flag set both globals to
// 1.0; root update seam.
pub fn init_sky_0057c230(has_root_parent: bool, has_node: bool, extras: [bool; 4],
    global_flag: bool, log: &mut Vec<String>) -> Vec<&'static str> {
    let mut ev = Vec::new();
    if has_root_parent { ev.push("detach_old"); }
    ev.push(if has_node { "root_given" } else { "root_new_b0_1_flags_or_2" });
    ev.push("root_pos_global");
    let names = ["other", "plain_a", "plain_b", "cond"];
    for (i, n) in names.iter().enumerate() {
        if extras[i] { ev.push("delete_extra"); }
        if i == 3 && !global_flag { ev.push("extra_cond_none"); continue; }
        ev.push(match *n { "other" => "new_other_init_mode", "plain_a" => "new_a_init", "plain_b" => "new_b_init", _ => "new_cond_init" });
    }
    ev.push("new_child_attach");
    ev.push("alpha_configure_attach");
    if global_flag { ev.push("globals_set_1"); }
    ev.push("root_update");
    log.extend(ev.iter().map(|s| s.to_string()));
    ev
}
