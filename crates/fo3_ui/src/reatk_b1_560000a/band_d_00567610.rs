// 0x00567610: copy a topic info record; event log preserves call order.
pub enum PerkKind {
    Perk,
    ActorValue,
    Other,
}
pub fn copy_topic_info(
    topic_present: bool,
    add_topics: &[u32],
    responses: &[u32],
    perk: Option<PerkKind>,
    has_unk38: bool,
    events: &mut Vec<String>,
    copied_responses: &mut Vec<u32>,
) {
    if !topic_present {
        return;
    }
    events.push("register".into());
    events.push("copy_data".into());
    events.push("rebuild".into());
    for t in add_topics {
        events.push(format!("add_topic:{}", t));
    }
    events.push("clear_responses".into());
    for r in responses {
        copied_responses.push(*r);
        events.push(format!("copy_response:{}", r));
    }
    events.push("set_prompt".into());
    match perk {
        Some(PerkKind::Perk) => events.push("set_perk".into()),
        Some(PerkKind::ActorValue) => events.push("set_actor_value".into()),
        Some(PerkKind::Other) => events.push("assign_perk_direct".into()),
        None => events.push("set_perk_null".into()),
    }
    events.push("set_difficulty".into());
    events.push("set_speaker".into());
    events.push("link0".into());
    events.push("link1".into());
    events.push("set_info_index".into());
    events.push("copy_conditions".into());
    if has_unk38 {
        events.push("copy_unk38".into());
    }
    events.push("set_quest".into());
    events.push("set_initialized".into());
}
