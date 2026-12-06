//! Group g1b: line-box append, sequence activation, animation update, model load.

// ---- 00bf7d90: append an item node to a line box, wrapping when full ----
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct BoxState {
    pub has_link: bool,
    pub width_used: i32,   // m_10
    pub advance: i32,      // m_14
    pub capacity: i32,     // m_18
    pub line_step: i32,    // m_1c
    pub counts: [i32; 8],
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct ItemInfo {
    pub text_empty: bool,
    pub kind: usize,
    pub font_size: f32,
    pub glyph_extent: f32,
    pub glyph_voffset: f32,
}

#[derive(Clone, Copy, PartialEq, Debug)]
pub struct NewNode {
    pub advance: i32, // m_14
    pub step: i32,    // m_1c
}

#[derive(Clone, PartialEq, Debug)]
pub enum AppendOutcome {
    NoNode,
    Appended,
    Wrapped { new_box_used: i32 },
}

/// Returns (outcome, offset_used). `pooled` models the seam pooled-node path.
pub fn append_to_box(
    state: &mut BoxState,
    item: Option<&ItemInfo>,
    mut index: i32,
    pooled: Option<NewNode>,
    fresh: NewNode,
) -> (AppendOutcome, i32) {
    let mut offset = 0i32;
    while index > 1 {
        offset += state.line_step;
        index -= 1;
    }
    let (node, pooled_path) = if state.has_link && index == 0 {
        (pooled, true)
    } else {
        (Some(fresh), false)
    };
    if !pooled_path {
        index = 0;
    }
    let _ = index;
    if let (Some(it), true) = (item, item.map(|i| i.text_empty).unwrap_or(false)) {
        state.line_step = it.font_size as i32 + (it.glyph_extent - it.glyph_voffset) as i32;
    }
    match node {
        Some(n) => {
            if state.width_used + n.advance + n.step > state.capacity {
                let mut new_box = BoxState { counts: [0; 8], ..*state };
                new_box.width_used = n.advance;
                if let Some(it) = item {
                    if it.text_empty {
                        new_box.counts[it.kind] += 1;
                    }
                }
                (AppendOutcome::Wrapped { new_box_used: new_box.width_used }, offset)
            } else {
                state.width_used += n.advance + n.step;
                if let Some(it) = item {
                    if it.text_empty {
                        state.counts[it.kind] += 1;
                    }
                }
                (AppendOutcome::Appended, offset)
            }
        }
        None => {
            if let Some(it) = item {
                if it.text_empty {
                    state.counts[it.kind] += 1;
                }
            }
            (AppendOutcome::NoNode, offset)
        }
    }
}

// ---- 00bfdec0: activate a named controller sequence ----
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SeqState {
    pub has_node: bool,
    pub has_parent: bool,
    pub found: bool,
    pub found_state: i32,
    pub child: Option<i32>, // child sequence state if present
    pub activate_result: bool,
}

#[derive(Clone, PartialEq, Debug)]
pub enum SeqEvent {
    AnimUpdate(f32, bool),
    DeactivateChild,
    DeactivateFound,
    Activate,
    SetBit8,
}

pub fn activate_sequence(s: &SeqState, name: Option<&str>) -> (bool, Vec<SeqEvent>) {
    let mut events = Vec::new();
    if !s.has_node || !s.has_parent || name.is_none() {
        return (false, events);
    }
    if !s.found {
        return (false, events);
    }
    let activated = false;
    if let Some(child_state) = s.child {
        if child_state == 1 {
            events.push(SeqEvent::AnimUpdate(1.0, true));
        }
        events.push(SeqEvent::DeactivateChild);
    }
    if !activated {
        if s.found_state != 0 {
            events.push(SeqEvent::DeactivateFound);
        }
        events.push(SeqEvent::Activate);
        if s.activate_result {
            events.push(SeqEvent::SetBit8);
            return (true, events);
        }
    }
    (false, events)
}

// ---- 00bfe1b0: per-frame animation tile update ----
pub const TIME_SENTINEL: f32 = -3.4028235e38;

#[derive(Clone, PartialEq, Debug)]
pub struct AnimState {
    pub current_name: Option<String>,
    pub name_trait: Option<String>,
    pub activate_by_name_ok: bool,
    pub has_node: bool,
    pub has_manager: bool,
    pub flag_fa3: bool,
    pub has_sequence: bool,
    pub seq_time: f32,
    pub seq_duration: f32,
    pub delta_time: f32,
    pub finished: bool, // seam: interface finished check
}

#[derive(Clone, PartialEq, Debug)]
pub enum AnimEvent {
    Update(f32),
    Tick,
    DeactivateAndClear,
}

pub fn update_animation(
    s: &mut AnimState,
    value: f32,
    force: bool,
    events: &mut Vec<AnimEvent>,
) -> bool {
    if (s.current_name.is_some() || s.name_trait.is_some()) && s.current_name != s.name_trait {
        s.current_name = s.name_trait.clone();
        if s.current_name.as_ref().map(|n| !n.is_empty()).unwrap_or(false) && !s.activate_by_name_ok {
            s.current_name = None;
        }
    }
    if !s.has_node || !s.has_manager || !s.flag_fa3 {
        return false;
    }
    if !s.flag_fa3 {
        events.push(AnimEvent::Tick); // canon: unreachable flag set on node; kept as event
    }
    if !s.has_sequence {
        return false;
    }
    if s.seq_time == TIME_SENTINEL {
        events.push(AnimEvent::Update(0.0));
    } else if value == -1.0 {
        let mut t = s.seq_time + s.delta_time;
        let dur = s.seq_duration;
        while t > dur {
            t -= dur;
        }
        events.push(AnimEvent::Tick);
        events.push(AnimEvent::Update(t));
        if s.finished {
            events.push(AnimEvent::DeactivateAndClear);
            s.has_sequence = false;
        }
    } else if force || value > 1.0 {
        let dur = s.seq_duration;
        let c = dur.min((0.0f32).max(dur * value));
        events.push(AnimEvent::Update(c));
    } else {
        events.push(AnimEvent::Update(value));
    }
    true
}

// ---- 00bfe5d0: load a model file beneath the tile node ----
#[derive(Clone, PartialEq, Debug)]
pub enum LoadEvent {
    SetFilename(String),
    LoadModel,
    ClearNode,
    SetFlag20000(bool),
    CloneFromParent,
    AttachController,
    ClearChildren,
    ConvertShaders,
    AttachChild,
    SetTraitFa8,
    SetCulled(bool),
    UpdateNode,
    XorFlag40,
    Mark(u32),
    GlobalA,
    GlobalB,
}

pub fn load_model(
    name: Option<&str>,
    base_dir: &str,
    load_succeeds: bool,
    load_flag: bool,
    has_parent: bool,
    visible_flag: bool,
    flags: &mut u32,
    events: &mut Vec<LoadEvent>,
) -> bool {
    let name = match name {
        Some(n) => n,
        None => return false,
    };
    let path = if name.contains("\\Data") {
        name.to_string()
    } else {
        format!("{}\\\\{}", base_dir, name)
    };
    events.push(LoadEvent::SetFilename(path));
    events.push(LoadEvent::LoadModel);
    if !load_succeeds {
        events.push(LoadEvent::ClearNode);
        return false;
    }
    events.push(LoadEvent::SetFlag20000(load_flag));
    if has_parent {
        events.push(LoadEvent::CloneFromParent);
    }
    events.push(LoadEvent::AttachController);
    events.push(LoadEvent::ClearChildren);
    events.push(LoadEvent::ConvertShaders);
    events.push(LoadEvent::AttachChild);
    events.push(LoadEvent::SetTraitFa8);
    events.push(LoadEvent::SetCulled(!visible_flag));
    events.push(LoadEvent::UpdateNode);
    if *flags & 0x40 != 0 {
        *flags ^= 0x40;
        events.push(LoadEvent::XorFlag40);
    }
    events.push(LoadEvent::Mark(9));
    events.push(LoadEvent::GlobalA);
    events.push(LoadEvent::GlobalB);
    true
}
