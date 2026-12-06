// 0x00561740: build the two face-generation nodes; returns the event log.
pub fn build_face_nodes(
    swap: bool,
    actor_form_id: Option<u32>,
    events: &mut Vec<String>,
) -> bool {
    events.push("zero_outputs".into());
    events.push("create_biped".into());
    events.push("node_a:BSFaceGenNiNodeBiped:flag69=true:flag71=true".into());
    events.push("node_b:BSFaceGenNiNodeSkinned:flag69=false:flag71=false".into());
    events.push("build_appearance".into());
    events.push("apply_appearance".into());
    if swap {
        events.push("swap_geometry_a".into());
        events.push("swap_geometry_b".into());
    }
    if actor_form_id == Some(7) {
        events.push("facegen_flag_a".into());
        events.push("facegen_flag_b".into());
    }
    true
}
