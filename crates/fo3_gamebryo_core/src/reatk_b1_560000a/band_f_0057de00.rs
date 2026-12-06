// 0x0057de00: weather selection and blend update.
pub struct WeatherState {
    pub flags: u32,
    pub queued: Option<u32>,
    pub region: Option<u32>,
    pub previous: Option<u32>,
    pub override_w: Option<u32>,
    pub hour: f32,
    pub last_update: f32,
    pub blend: f32,
    pub field110: f32,
}
pub struct WeatherInputs {
    pub has_climate: bool,
    pub volatility: u32,
    pub climate_pick: Option<u32>,
    pub fallback_pick: u32,
    pub has_regions: bool,
    pub loading: bool,
    pub cell_weather: Option<u32>,
    pub mode: i32,
    pub duration: f32,
    pub blend_adjust: f32,
}
pub fn update_weather(st: &mut WeatherState, inp: &WeatherInputs, events: &mut Vec<String>) {
    if !inp.has_climate {
        return;
    }
    let elapsed = st.hour + if st.hour < st.last_update { 24.0 } else { 0.0 } - st.last_update;
    let threshold = 1.0 + (255 - inp.volatility) as f32 * 22.0 * (1.0f32 / 255.0);
    if (st.flags & 1) != 0 || st.queued.is_none() || (elapsed > threshold && st.previous.is_none()) {
        st.queued = inp.climate_pick.or(Some(inp.fallback_pick));
        if inp.has_regions {
            events.push("reset_regions".into());
        }
    }
    let mut use_default = st.override_w.is_none();
    if st.region.is_some() && inp.loading {
        use_default = false;
    }
    let p = if use_default {
        let mut p = st.queued;
        if let Some(cw) = inp.cell_weather {
            if inp.mode != 2 {
                p = Some(cw);
            }
        }
        p
    } else {
        st.override_w
    };
    if let Some(pv) = p {
        if (st.previous.is_none() || (st.flags & 0x10) != 0) && Some(pv) != st.region {
            if (st.flags & 0x10) != 0 || inp.mode == 1 {
                st.previous = None;
                events.push("stop_precip".into());
            } else {
                st.previous = st.region;
            }
            st.region = Some(pv);
            if !inp.loading {
                st.last_update = st.hour;
            }
            st.flags |= 1;
        } else {
            st.flags &= !1;
        }
    } else {
        st.flags &= !1;
    }
    if st.region.is_none() {
        st.blend = 0.0;
    } else if st.previous.is_none() {
        st.blend = 1.0;
    } else {
        st.blend = elapsed / inp.duration;
    }
    if st.flags & 8 != 0 {
        st.blend = (st.blend - st.field110) * (1.0 + inp.blend_adjust) + st.field110;
    }
    if st.blend > 1.0 {
        st.previous = None;
        st.blend = 1.0;
    }
}
