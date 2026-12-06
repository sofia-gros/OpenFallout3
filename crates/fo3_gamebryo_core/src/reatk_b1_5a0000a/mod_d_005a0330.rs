// ---------- 0x005a0330 ----------
#[derive(PartialEq, Debug)]
pub struct TreeNodeState {
    pub flags: u32,
    pub first: Option<Vec<Option<u32>>>,
    pub second: Option<Vec<Option<u32>>>,
    pub billboard_flags: u32,
    pub collision_attached: bool,
    pub last: f32,
}

pub fn tree_node_construct(
    base_flags: u32,
    billboard_flags_in: u32,
    count_a: u16,
    count_b: u16,
    controller_present: bool,
    data_body_present: bool,
    events: &mut Vec<String>,
) -> TreeNodeState {
    events.push("set_mode:6".into());
    let flags = base_flags | 2;
    events.push("attach:0:plain".into());
    events.push("attach:1:plain".into());
    let billboard_flags = (billboard_flags_in & !6u32) | 1;
    events.push("rotate:-1.57079637:1:0:0".into());
    events.push("attach:2:billboard".into());
    let first = if count_a != 0 { Some(vec![None; count_a as usize]) } else { None };
    let second = if count_b != 0 { Some(vec![None; count_b as usize]) } else { None };
    events.push("init_extra:1".into());
    let body = controller_present || data_body_present;
    let mut collision_attached = false;
    if body {
        events.push(if controller_present { "collision_bind:controller".into() } else { "collision_bind:data".into() });
        events.push("collision_attach".into());
        collision_attached = true;
    }
    TreeNodeState { flags, first, second, billboard_flags, collision_attached, last: 0.0 }
}

