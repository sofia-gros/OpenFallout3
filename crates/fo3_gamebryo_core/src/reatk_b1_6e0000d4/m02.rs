//! 006fc210: positional sound playback for an event.
//! Trace: p60 flag first; pos/dist (player branch keeps dist 0 and uses the
//! player world pos); material/special/fallback resolution; event lookup by
//! id; first/second/primary played when dist < range; flag re-lookup id 4.

#[derive(Clone)]
pub struct SoundObj {
    pub name: Option<String>,
    pub settings_v0: u32,
}
#[derive(Clone)]
pub struct Event {
    pub first: Option<SoundObj>,
    pub second: Option<SoundObj>,
}
#[derive(Clone)]
pub struct Group {
    pub events: Vec<(i32, Event)>,
}
impl Group {
    pub fn get(&self, id: i32) -> Option<&Event> {
        self.events.iter().find(|(k, _)| *k == id).map(|(_, v)| v)
    }
}
pub struct ActorInfo {
    pub is_actor: bool,
    pub primary: Option<SoundObj>,
    pub group: Option<Group>,
}
pub struct SoundIn {
    pub p60_flag: bool,
    pub pos: [f32; 3],
    pub actor_is_player: bool,
    pub player_pos: [f32; 3],
    pub ref_pos: [f32; 3],
    pub event_id: i32,
    pub material: Option<Group>,
    pub actor: Option<ActorInfo>,
    pub global_fallback: Option<Group>,
}
pub struct Play {
    pub name: String,
    pub pos: [f32; 3],
}

fn range_of(o: &SoundObj) -> f32 {
    (((o.settings_v0 >> 8) as u8) as f32) * 100.0
}
fn play_at(o: &SoundObj, pos: [f32; 3], dist: f32, out: &mut Vec<Play>) {
    if dist < range_of(o) {
        out.push(Play { name: o.name.clone().unwrap_or_else(|| "<default>".to_string()), pos });
    }
}

pub fn play_sounds(inp: &SoundIn) -> Vec<Play> {
    let flag = inp.p60_flag;
    let mut pos = inp.pos;
    let mut dist = 0.0f32;
    if !inp.actor_is_player {
        let d = [pos[0] - inp.ref_pos[0], pos[1] - inp.ref_pos[1], pos[2] - inp.ref_pos[2]];
        dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
    } else {
        pos = inp.player_pos;
    }
    let mut special = false;
    let mut fallback: Option<&Group> = None;
    if let Some(m) = &inp.material {
        fallback = Some(m);
    } else if let Some(a) = &inp.actor {
        if a.is_actor {
            special = true;
        } else {
            fallback = inp.global_fallback.as_ref();
        }
    } else {
        return Vec::new();
    }
    let mut primary: Option<&SoundObj> = None;
    let mut group: Option<&Group> = None;
    if special {
        let a = inp.actor.as_ref().unwrap();
        primary = a.primary.as_ref();
        group = a.group.as_ref();
    } else if let Some(f) = fallback {
        group = Some(f);
    }
    let mut out = Vec::new();
    let mut first: Option<&SoundObj> = None;
    let mut second: Option<&SoundObj> = None;
    if let Some(g) = group {
        if let Some(ev) = g.get(inp.event_id) {
            first = ev.first.as_ref();
            second = ev.second.as_ref();
        }
    }
    if let Some(o) = first { play_at(o, pos, dist, &mut out); }
    if let Some(o) = second { play_at(o, pos, dist, &mut out); }
    if let Some(o) = primary { play_at(o, pos, dist, &mut out); }
    if flag {
        if let Some(g) = group {
            if let Some(ev) = g.get(4) {
                if let Some(o) = &ev.first { play_at(o, pos, dist, &mut out); }
                if let Some(o) = &ev.second { play_at(o, pos, dist, &mut out); }
            }
        }
    }
    out
}
