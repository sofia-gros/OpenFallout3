// Band E drafts.
// 00577490 moon quad: context 33 seam; pre-init seam; two quads from count
// extent (geometry via band_c helper values passed in), colours (1,0,0,1);
// alpha property (blend, source 6, dest 0, sort) on first shape; shader
// passes kind 6 then 7; mode 3|2: moon-shadow texture seam on second shape,
// enable = texture present, state = 2; two nodes attach order (tertiary to
// main, then secondary to main — canon: main attach tertiary first);
// positions (0,512,0) and rotation -1.5707963705062866 for both shapes;
// final update seam.
pub fn build_moon_00577490(mode: u8, tex_present: bool, log: &mut Vec<String>) -> i32 {
    log.push("scope_33".into()); log.push("pre_init".into());
    log.push("quad_a".into()); log.push("quad_b".into());
    log.push("alpha_blend_src6_dest0_sort".into());
    log.push("shader_pass_k6".into()); log.push("shader_pass_k7".into());
    let mut state = 0;
    if mode == 3 || mode == 2 {
        log.push("moon_shadow_texture".into());
        log.push(format!("shape_b_enable_{tex_present}"));
        state = 2;
    }
    log.push("attach_tertiary_to_main".into()); log.push("attach_secondary_to_main".into());
    log.push("pos_0_512_0_rot_-1.5707963705062866".into());
    log.push("final_update".into());
    state
}
// 00569e40 target switch: no proc -> return; current = proc result's target
// seam; equal -> return; switch seam; null target -> return (after switch);
// notify seam with packed value 0xff101019 (see MAPPING).
pub fn switch_target_00569e40(has_proc: bool, current: Option<u32>, target: Option<u32>,
                              log: &mut Vec<String>) -> Option<u32> {
    if !has_proc { return None; }
    if current == target { return None; }
    log.push("switch".into());
    let t = target?;
    log.push(format!("notify_pack_{:08x}", 0xff10_1019u32));
    Some(t)
}
pub fn pack_be(a: u8, b: u8, c: u8, d: u8) -> u32 {
    ((a as u32) << 24) | ((b as u32) << 16) | ((c as u32) << 8) | (d as u32)
}
// 0057ef20 stars load: name present and non-empty: build path seam, load
// seam; success requires load ok, loader kind == 1, and top matches type
// seam: then node flags |= 0x20, detach old, assign, flags |= 2, attach,
// update, return. Any failure (or empty/absent name): flags &= !0x20.
pub fn load_stars_0057ef20(name: Option<&str>, load_ok: bool, loader_kind: u32,
    type_match: bool, flags: &mut u32, log: &mut Vec<String>) -> bool {
    let ok_name = matches!(name, Some(n) if !n.is_empty());
    if ok_name && load_ok && loader_kind == 1 && type_match {
        *flags |= 0x20;
        log.push("detach_old".into()); log.push("assign".into());
        log.push("flags_or_2".into()); log.push("attach".into()); log.push("update".into());
        return true;
    }
    *flags &= !0x20u32;
    false
}
// 00573ae0 tracker: radius = (base*base)*conv, player pos * conv per comp.
// Active block: timer -= dt; iterate list until done or global stop seam;
// per item: range seam -> kind seam -> actor resolve (item + 0x10 byte
// offset seam precomputed) -> distance *= conv2 seam; kind 1 begin seam,
// kind 2 end seam. Outer/group/entry walk (link offsets -4 / -0x10 seams
// precomputed as iteration): unseen in map seam and range+kind==1 ->
// two group seams. Purge seam (0, height=true, keep=false). Limit block:
// time seam > threshold seam -> copy time seam value.
pub fn track_00573ae0(active: bool, dt: f32, timer: &mut f32, base: f32, conv: f32,
    items: &[(bool, u8, bool)], unseen_in_range: usize, log: &mut Vec<String>) -> f32 {
    let radius = (base * base) * conv;
    if active {
        *timer -= dt;
        log.push(format!("radius_{radius}"));
        for (i, (in_range, kind, has_actor)) in items.iter().enumerate() {
            if !in_range { continue; }
            if *kind == 0 { continue; }
            if *has_actor {
                if *kind == 1 { log.push(format!("begin_actor_{i}")); }
                else if *kind == 2 { log.push(format!("end_actor_{i}")); }
            }
        }
        for i in 0..unseen_in_range { log.push(format!("group_register_{i}")); }
        log.push("purge_0_height_nokeep".into());
    }
    log.push("limit_check".into());
    radius
}
// 005633f0 voice path: build text seam; file seam for source index 0 — null
// file -> false (before race logic). Race: source base race; else by form
// type 0x2a/0x2b -> form race-part, 0x16 -> form race field, else owner seam
// (null owner -> false); null race -> false. Race name null -> false; file
// name null -> false. Format seam with (out, format seam, filename, name,
// text, global seam) in canon order; true.
pub fn voice_path_005633f0(has_file: bool, source_race: Option<u32>, form_type: u8,
    form_race: Option<u32>, owner_race: Option<u32>, has_race_name: bool,
    has_file_name: bool, log: &mut Vec<String>) -> bool {
    log.push("build_text".into());
    if !has_file { return false; }
    let race = match source_race {
        Some(r) => Some(r),
        None => match form_type {
            0x2a | 0x2b | 0x16 => form_race,
            _ => owner_race,
        },
    };
    if race.is_none() { return false; }
    if !has_race_name { return false; }
    if !has_file_name { return false; }
    log.push("format_voice_path".into());
    true
}
// 0057d010 sky textures: clouds loop (count seam): per i, texture present
// and name length > 0: build path seam; file-exists seam and cloud slot-5
// seam -> load seam + assign via slot-3 seam. Primary/secondary moons:
// load seam on the constant path seam, assign if present, visible =
// present, status = 2. Sun: two texture slots from climate seam index 0
// (canon re-queries for the second), second path may switch to alt seam
// constant when seam flag false and name matches seam constant; visibility
// of slots 2 and 4 follow each load. Stars: stars-name seam call.
pub fn sky_textures_0057d010(has_clouds: bool, loading: bool, cloud_count: usize,
    cloud_ok: &[bool], moons: [bool; 2], has_sun: bool, sun_name_ok: bool,
    sun_tex: [bool; 2], alt_match: bool, alt_flag: bool, has_stars: bool,
    log: &mut Vec<String>) {
    if has_clouds && !loading {
        for i in 0..cloud_count {
            if cloud_ok.get(i).copied().unwrap_or(false) {
                log.push(format!("cloud_tex_{i}"));
            }
        }
    }
    for (m, present) in moons.iter().enumerate() {
        log.push(format!("moon_{m}_load"));
        log.push(format!("moon_{m}_visible_{present}"));
        log.push(format!("moon_{m}_status_2"));
    }
    if has_sun {
        let mut tex = false;
        if sun_name_ok { tex = sun_tex[0]; log.push("sun_first_load".into()); }
        log.push(format!("sun_second_visible_{tex}"));
        if sun_name_ok {
            let alt = !alt_flag && alt_match;
            log.push(format!("sun_glare_alt_{alt}"));
            tex = sun_tex[1];
            if tex { log.push("sun_glare_assign".into()); }
        }
        log.push(format!("sun_fourth_visible_{tex}"));
    }
    if has_stars { log.push("stars_by_name".into()); }
}
// 00575e80 clouds load: pre-init seam on target; stream open seam for the
// clouds mesh path — failure: nothing more. Loader seam; attach node seam;
// iterate root children: those with flag seam set are stored and attached,
// count increments; cloud count = min(count, 4).
pub fn load_clouds_00575e80(stream_ok: bool, child_flags: &[bool], log: &mut Vec<String>) -> usize {
    log.push("pre_init".into());
    if !stream_ok { return 0; }
    log.push("loader".into()); log.push("attach_node".into());
    let mut count = 0usize;
    for (i, f) in child_flags.iter().enumerate() {
        if *f { log.push(format!("attach_cloud_{i}")); count += 1; }
    }
    if count > 4 { count = 4; }
    count
}
