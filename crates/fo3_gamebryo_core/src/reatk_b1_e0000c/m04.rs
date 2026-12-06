//! Group 4 drafts: helper registration, global map sweep, weather defaults,
//! water form copy, value source, emittance support, sound tree walk, scaling.

/// 0x004edba0: fetch the embedded helper's counterpart; when present,
/// register this owner with it; then the three fixed virtual calls.
pub fn register_helper(helper_present: bool, log: &mut Vec<String>) {
    if helper_present {
        log.push("register".to_string());
    }
    log.push("vfc4:1".to_string());
    log.push("vfc8:1".to_string());
    log.push("vf1cc:0:0".to_string());
}

#[derive(Clone, Copy)]
pub struct ResInfo {
    pub unk18: i32,
    pub y_inner: Option<i32>,
}

#[derive(Clone, Copy)]
pub struct MapOwner {
    pub id: i32,
    pub res: Option<ResInfo>,
    pub kind: i32,
    pub sub_lookup: Option<i32>,
}

/// 0x004ef9b0: sweep the global map; per pair, skip when the key's inner
/// value already matches its resource token, otherwise run the two virtual
/// calls and link matching kinds. The map is cleared at the end.
/// (A null resource is dereferenced by the canon body on the call path;
/// that is undefined behaviour, modelled here with token 0.)
pub fn sweep_map(
    entries: &[Option<(MapOwner, MapOwner)>],
    kind_a: i32,
    kind_b: i32,
    log: &mut Vec<String>,
) {
    for entry in entries {
        if let Some((key, val)) = entry {
            if let Some(res) = &key.res {
                let v = res.y_inner.unwrap_or(0);
                if v == res.unk18 {
                    continue;
                }
            }
            let ebp = match key.sub_lookup {
                Some(t) => t,
                None => continue,
            };
            let o1 = key.res.map(|r| r.unk18).unwrap_or(0);
            log.push(format!("call_e8:{}", o1));
            log.push(format!("call_dc:{}:1", ebp));
            if val.kind == kind_a || val.kind == kind_b {
                if key.id != val.id {
                    log.push("link".to_string());
                }
            }
        }
    }
    log.push("map_clear".to_string());
}

pub struct WeatherState {
    pub cloud_count: i32,
    pub weather_colors: [u32; 40],
    pub flags: [u8; 15],
    pub fog: [f32; 6],
    pub speeds: [u8; 4],
    pub cloud_colors: [u32; 16],
}

/// 0x004ff3e0: reset weather defaults: 3 cloud layers, all colours/flags
/// zeroed, fog distances zeroed except the last two at 1.0.
pub fn weather_defaults() -> WeatherState {
    WeatherState {
        cloud_count: 3,
        weather_colors: [0; 40],
        flags: [0; 15],
        fog: [0.0, 0.0, 0.0, 0.0, 1.0, 1.0],
        speeds: [0; 4],
        cloud_colors: [0; 16],
    }
}

#[derive(Clone)]
pub struct WaterFormState {
    pub f71: u8,
    pub f70: u8,
    pub data: [f32; 49],
    pub f7c: i32,
    pub f178: i32,
    pub f148: i32,
    pub f14c: i32,
    pub f150: i32,
    pub material: Option<String>,
}

impl Default for WaterFormState {
    fn default() -> Self {
        WaterFormState {
            f71: 0, f70: 0, data: [0.0; 49], f7c: 0, f178: 0, f148: 0,
            f14c: 0, f150: 0, material: None,
        }
    }
}

/// 0x004ff060: copy from a source water form (dynamic cast seam: None means
/// the cast failed and nothing happens). Field copy order follows the trace,
/// including f71 before f70 and the whole data block before the tail fields.
pub fn copy_water_form(dst: &mut WaterFormState, src: Option<&WaterFormState>, log: &mut Vec<String>) {
    let src = match src {
        Some(s) => s,
        None => return,
    };
    log.push("base_copy".to_string());
    dst.f71 = src.f71;
    dst.f70 = src.f70;
    dst.data = src.data;
    dst.f7c = src.f7c;
    dst.f178 = src.f178;
    dst.f148 = src.f148;
    dst.f14c = src.f14c;
    dst.f150 = src.f150;
    log.push("tex_copy".to_string());
    let name = src.material.clone().unwrap_or_default();
    dst.material = Some(name.clone());
    log.push(format!("set_name:{}", name));
}

#[derive(Debug, PartialEq)]
pub enum ValueSource {
    FromResult(i32),
    FromSlot(i32),
}

/// 0x004e7940: prefer the list result's value field; fall back to the slot.
pub fn value_source(result_value: Option<i32>, slot_value: i32) -> ValueSource {
    match result_value {
        Some(v) => ValueSource::FromResult(v),
        None => ValueSource::FromSlot(slot_value),
    }
}

/// 0x004ec740: type 0x1e with emittance data supports emittance directly;
/// otherwise a present 3D is checked, and a failed check with emittance
/// data produces the debug message.
pub fn supports_emittance(
    base_type: Option<u8>,
    emittance: bool,
    obj3d_check: Option<bool>,
    editor_name: &str,
    form_id: u32,
    log: &mut Vec<String>,
) -> bool {
    let mut result = false;
    if base_type == Some(0x1e) && emittance {
        return true;
    }
    if let Some(check) = obj3d_check {
        result = check;
        if !result && emittance {
            log.push(format!(
                "debug:3D for Ref '{}' ({:08X}) does not support external emittance but ref has explicit emittance data",
                editor_name, form_id
            ));
        }
    }
    result
}

#[derive(Clone)]
pub struct SoundRecord {
    pub has_sound: bool,
    pub mapped_flags: i32,
    pub form_id: i32,
}

#[derive(Clone)]
pub struct SoundNode {
    pub culled: bool,
    pub is_sound: bool,
    pub record: Option<SoundRecord>,
    pub extra_present: bool,
    pub world: (f32, f32, f32),
    pub is_node: bool,
    pub children: Vec<SoundNode>,
}

/// 0x004ef680: recursive sound update. A culled node stops its whole
/// subtree. Sound nodes with a sounding record: when stopped, remove and
/// stop the extra; when running and missing, create and attach it.
/// The flag mapping seam is evaluated in the canon trace twice with the
/// same result; flags = mapped|2 when mapped != 0, else 0x102.
pub fn walk_sounds(node: &SoundNode, stop_in: bool, log: &mut Vec<String>) {
    let mut stop = stop_in;
    if node.culled {
        stop = true;
    }
    if node.is_sound {
        if let Some(rec) = &node.record {
            if rec.has_sound {
                if stop {
                    if node.extra_present {
                        log.push("remove_extra".to_string());
                        log.push("handle_stop1".to_string());
                        log.push("handle_stop2".to_string());
                    }
                } else if !node.extra_present {
                    let flags = if rec.mapped_flags != 0 {
                        rec.mapped_flags | 2
                    } else {
                        0x102
                    };
                    log.push(format!("audio_create:{}:{}", rec.form_id, flags));
                    log.push("handle_attach".to_string());
                    log.push(format!(
                        "handle_pos:{}:{}:{}",
                        node.world.0, node.world.1, node.world.2
                    ));
                    log.push("handle_flag:false".to_string());
                    log.push("add_extra".to_string());
                }
            }
        }
    }
    if node.is_node {
        for child in &node.children {
            walk_sounds(child, stop, log);
        }
    }
}

pub struct ScaleForm {
    pub type_id: u8,
    pub scale13c: f32,
    pub scale1d4: f32,
}

/// 0x004e6d80: scale the base value by the form's per-type scale field.
pub fn scaled_value(base: f32, form: Option<&ScaleForm>) -> f32 {
    let mut result = base;
    if let Some(f) = form {
        match f.type_id {
            0x2a => result *= f.scale1d4,
            0x2b => result *= f.scale13c,
            _ => {}
        }
    }
    result
}
