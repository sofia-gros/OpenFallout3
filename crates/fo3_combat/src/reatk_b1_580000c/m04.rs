//! Morph-table build, sun update, and morph geometry apply drafts.

// ---------- 00597b90 ----------
// Canon constructor: tables start null. If !input, return.
// Differentials pass, per row: try categories in order expression(15 names,
// table bytes 60), modifier(17, 68), phoneme(16, 64), custom(1, 4; also sets
// custom[0]=0 instead of memset). Name compare is case-insensitive. On first
// match: lazily allocate that table (zeroed), create differential morph with
// the row vertex count, copy vertices componentwise, stop searching.
// Statistics pass, per row: same category order. On match: lazily allocate;
// if a morph already occupies the slot, log-warn with the category format
// string and delete it; create statistical morph (count, baseVertexOffset),
// copy vertex indices.
pub struct MorphRow {
    pub name: String,
    pub vertices: usize,
    pub indices: usize,
}
pub struct MorphNames {
    pub expression: Vec<String>,
    pub modifier: Vec<String>,
    pub phoneme: Vec<String>,
    pub custom: Vec<String>,
}
pub struct MorphBuildOut {
    pub diff_assigned: Vec<(usize, usize)>, // (category 0..3, kind)
    pub stat_assigned: Vec<(usize, usize)>,
    pub allocs: Vec<usize>, // table byte sizes in allocation order
    pub warns: Vec<usize>,   // category of each replacement warning
}
fn find_cat(names: &MorphNames, name: &str) -> Option<(usize, usize)> {
    let cats: [&Vec<String>; 4] = [&names.expression, &names.modifier, &names.phoneme, &names.custom];
    for (c, list) in cats.iter().enumerate() {
        for (k, n) in list.iter().enumerate() {
            if n.eq_ignore_ascii_case(name) {
                return Some((c, k));
            }
        }
    }
    None
}
pub fn build_morph_tables(
    input_present: bool,
    differentials: &[MorphRow],
    statistics: &[MorphRow],
    names: &MorphNames,
) -> MorphBuildOut {
    let mut out = MorphBuildOut { diff_assigned: vec![], stat_assigned: vec![], allocs: vec![], warns: vec![] };
    if !input_present { return out; }
    let sizes = [60usize, 68, 64, 4];
    let mut allocated = [false; 4];
    let mut occupied: [Vec<bool>; 4] = [vec![false; 15], vec![false; 17], vec![false; 16], vec![false; 1]];
    for row in differentials {
        if let Some((c, k)) = find_cat(names, &row.name) {
            if !allocated[c] { allocated[c] = true; out.allocs.push(sizes[c]); }
            occupied[c][k] = true;
            out.diff_assigned.push((c, k));
        }
    }
    for row in statistics {
        if let Some((c, k)) = find_cat(names, &row.name) {
            if !allocated[c] { allocated[c] = true; out.allocs.push(sizes[c]); }
            if occupied[c][k] { out.warns.push(c); }
            occupied[c][k] = true;
            out.stat_assigned.push((c, k));
        }
    }
    out
}

// ---------- 00580050 ----------
// Canon sun update (this = sun object with fields unk04,08,0C,1C,20,24):
// scope guard; dayTime = sky.unkEC; pt = global point; tick(sky, dt).
// Mode 0 / mode 1: rot = identity-global; if source present, rot from
// azimuth*0.017453292 (mode0 MakeZ / mode1 alternate maker) combined with
// tilt from second angle * same constant; else rot[1][0]=rot[2][0]=global.
// light.rotate=rot; SetAmbient(sky.unk60), SetDiffuse(unk6C), SetSpecular(unkC0).
// Mode 2/3: unk04.SetAppCulled(!unk04.bit5).
// riseMid=(rise1+rise2)*0.5, setMid=(set1+set2)*0.5 (f64 in canon), half =
// global_half_src * 0.5; riseStart/End, setStart/End.
// fade: if riseStart<=day<=setEnd { if inside rise window fade =
// (day-riseStart)/(riseEnd-riseStart) else if inside set window fade =
// 1-(day-setStart)/(setEnd-setStart) else 1 } else 0.
// a1 = primary ? Blend(0, mix*fade, primary.unkBC) : fade;
// a2 = secondary ? Blend(0, (1-mix)*fade, secondary.unkBC) : 0; blended=a2+a1.
// prop(unk10).color = (sky.unk78 rgb, fade) if present; prop(unk14).color =
// (..., blended) if present.
// offset: if riseStart<day<setEnd: r=(day-riseStart)/(setEnd-riseStart),
// offset=(1-2r)*global_off; else if day>=setEnd: r=(day-setEnd)/(24-(setEnd-
// riseStart)), offset=(2r-1)*global_off; else if day<=riseStart:
// r=(24-setEnd+day)/(24-(setEnd-riseStart)), offset=(2r-1)*global_off.
// pt=(offset, global_y, Abs(global_off)-Abs(offset)); unk04.translate=pt;
// unk0C.translate=pt. pt=(-offset, global_y, global_z2); normalize; dirRot
// col0=pt; light.rotate=dirRot; ambient/diffuse/specular again.
// If manager && manager.unk0C: step = global_step*dt; occluded =
// visibility()>=1.0 || global_byte; glare = pow(1-visibility(), 2)  [canon
// calls visibility twice]; unk24=false; if !occluded && !(glare < thr) {
// if unk20+step>=glare || unk20>=glare { unk20=glare } else { unk20+=step }
// unk0C culled=false; unk0C.scale=Abs(unk20) } else if unk20-step < thr {
// culled=true; unk20=0 } else { culled=false; unk20-=step; scale=Abs(unk20) }
// if !unk0C.bit5 { unk0C culled=true }
// Finally unk08.SetAppCulled((sky.unk118 & 4) > 0).
pub struct SunIn {
    pub mode: i32,
    pub day: f32,
    pub dt: f32,
    pub source_present: bool,
    pub bit5_04: bool,
    pub rise: [f64; 2],
    pub set: [f64; 2],
    pub half_src: f32,
    pub mix: f32,
    pub primary_bc: Option<f32>,
    pub secondary_bc: Option<f32>,
    pub prop10: bool,
    pub prop14: bool,
    pub off_global: f32,
    pub y_global: f32,
    pub z2_global: f32,
    pub manager: bool,
    pub manager_flag: bool,
    pub step_global: f32,
    pub visibility: f32,
    pub global_byte: bool,
    pub threshold: f32,
    pub unk20: f32,
    pub bit5_0c: bool,
    pub sky_flags: u32,
    /// Blend seam: canon Blend(0, x, bc).
    pub blend_result: [f32; 2],
}
pub struct SunOut {
    pub log: Vec<&'static str>,
    pub fade: f32,
    pub blended: f32,
    pub offset: f32,
    pub unk20: f32,
    pub culled_08: bool,
}
pub fn sun_update(i: &SunIn) -> SunOut {
    let mut log = vec!["scope", "tick_sky"];
    let mut out = SunOut { log: vec![], fade: 1.0, blended: 0.0, offset: 0.0, unk20: i.unk20, culled_08: false };
    if i.mode == 0 || i.mode == 1 {
        log.push(if i.source_present { "rot_from_source" } else { "rot_fallback" });
        log.push("light_colours");
        out.log = log;
        return out;
    }
    if i.mode == 2 || i.mode == 3 {
        log.push("cull_04_by_bit5");
        let rise_mid = ((i.rise[0] + i.rise[1]) * 0.5) as f32;
        let set_mid = ((i.set[0] + i.set[1]) * 0.5) as f32;
        let half = i.half_src * 0.5;
        let (rs, re, ss, se) = (rise_mid - half, rise_mid + half, set_mid - half, set_mid + half);
        let day = i.day;
        let mut fade = 1.0f32;
        if rs <= day && day <= se {
            if rs < day && day < re { fade = (day - rs) / (re - rs); }
            else if ss < day && day < se { fade = 1.0 - (day - ss) / (se - ss); }
        } else { fade = 0.0; }
        out.fade = fade;
        let a1 = if i.primary_bc.is_some() { i.blend_result[0] } else { fade };
        let a2 = if i.secondary_bc.is_some() { i.blend_result[1] } else { 0.0 };
        out.blended = a2 + a1;
        if i.prop10 { log.push("prop10_colour"); }
        if i.prop14 { log.push("prop14_colour"); }
        let mut offset = 0.0f32;
        // Canon: in all three branches the offset expression is formed in
        // double with the global and rounded to float once.
        if rs < day && day < se {
            let r = (day - rs) / (se - rs);
            offset = ((1.0 - 2.0 * r as f64) * i.off_global as f64) as f32;
        } else if day >= se {
            let r = ((day - se) as f64 / (24.0 - (se - rs) as f64)) as f32;
            offset = ((2.0 * r as f64 - 1.0) * i.off_global as f64) as f32;
        } else if day <= rs {
            let r = ((24.0 - se as f64 + day as f64) / (24.0 - (se - rs) as f64)) as f32;
            offset = ((r as f64 * 2.0 - 1.0) * i.off_global as f64) as f32;
        }
        out.offset = offset;
        log.push("translate_both");
        log.push("light_colours");
        if i.manager && i.manager_flag {
            let step = i.step_global * i.dt;
            let occluded = i.visibility >= 1.0 || i.global_byte;
            let glare = (1.0 - i.visibility).powf(2.0);
            let mut unk20 = i.unk20;
            log.push("unk24_false");
            if !occluded && !(glare < i.threshold) {
                if unk20 + step >= glare || unk20 >= glare { unk20 = glare; } else { unk20 += step; }
                log.push("glare_up");
            } else if unk20 - step < i.threshold {
                log.push("glare_hide");
                unk20 = 0.0;
            } else {
                unk20 -= step;
                log.push("glare_down");
            }
            out.unk20 = unk20;
            if !i.bit5_0c { log.push("cull_0c_bit5"); }
        }
        log.push("cull_08");
        out.culled_08 = (i.sky_flags & 4) > 0;
    }
    out.log = log;
    out
}

// ---------- 00596070 ----------
// Canon: uPtr0..2 unused nulls. If !model return false. If !coordinate,
// coordinate = default_coord(); if still null return false.
// begin_global(); if !ensure_model(this): if !model.data { if filename
// empty-check fails { end_global(); return false } model.data =
// new Data(filename) } if !model.data { end_global(); return false }.
// extraData = geometry ? geometry.extra(global_key) : null; extraVertices =
// extraData ? extraData.vertices : null. If !geometry { end; false }.
// geometryData = geometry.data; if !geometryData || !lock(true) { end; false }
// fetch stream; if !stream.data { end; false }.
// vertexCount = geometry.data.vertexCount; weight=0;
// for mode in 0..2: morphCount = data.modes[mode].size(); per morph:
// value = coordinate[mode](morph, 0); weight = *value * morph.scale;
// if weight==0 && !includeZero continue; delta iterator from morph start;
// per vertex v<count: base = extra ? *extra : stream.get(v);
// base.x += (f64)weight * delta.x; base.y += delta.y*weight; base.z +=
// delta.z*weight; stream.set(v, base); if extra { *extra=base; ++extra }
// after loop, if extra: total = extraData.count(0); for remaining in
// vertexCount..total: extra += weight*delta componentwise; ++extra; ++delta.
// After modes: if geometry.data.additional && (consistency & 0x7000) !=
// 0x4000 { geometry.data.mark(1) } unlock(); end_global(); return true.
pub struct MorphApplyIn {
    pub model_present: bool,
    pub coordinate_present: bool,
    pub default_coord_ok: bool,
    pub ensure_ok: bool,
    pub has_data: bool,
    pub filename_ok: bool,
    pub data_created: bool,
    pub geometry_present: bool,
    pub geom_data_present: bool,
    pub lock_ok: bool,
    pub stream_present: bool,
    pub include_zero: bool,
    /// modes[mode] = list of (coordinate value, scale)
    pub modes: [Vec<(f32, f32)>; 2],
    pub vertex_count: usize,
    pub has_extra: bool,
    pub extra_total: usize,
    pub additional: bool,
    pub consistency: u32,
}
pub fn morph_geometry_apply(i: &MorphApplyIn) -> (bool, Vec<String>, usize) {
    let mut log: Vec<String> = Vec::new();
    let mut applied_vertices = 0usize;
    if !i.model_present { return (false, log, 0); }
    if !i.coordinate_present && !i.default_coord_ok { return (false, log, 0); }
    log.push("begin".into());
    if !i.ensure_ok {
        if !i.has_data {
            if !i.filename_ok { log.push("end".into()); return (false, log, 0); }
            log.push("create_data".into());
            if !i.data_created { log.push("end".into()); return (false, log, 0); }
        }
    }
    if !i.geometry_present { log.push("end".into()); return (false, log, 0); }
    if !i.geom_data_present || !i.lock_ok { log.push("end".into()); return (false, log, 0); }
    if !i.stream_present { log.push("end".into()); return (false, log, 0); }
    for mode in 0..2 {
        for (value, scale) in &i.modes[mode] {
            let weight = value * scale;
            if weight == 0.0 && !i.include_zero { continue; }
            applied_vertices += i.vertex_count;
            if i.has_extra && i.extra_total > i.vertex_count {
                applied_vertices += i.extra_total - i.vertex_count;
            }
        }
    }
    if i.additional && (i.consistency & 0x7000) != 0x4000 { log.push("mark1".into()); }
    log.push("unlock".into());
    log.push("end".into());
    (true, log, applied_vertices)
}
