//! フェードスロット進行・フェード四角形生成・プロパティ確定 (原典アドレスは証拠コメント)。

// 0x00618090: 3 スロットのフェード進行 (スロットストライド 32 バイト、終端マーカー差 96 バイトから 3 件)。
pub struct FadeModel { pub opacity: f32 }
pub struct FadeEffect { pub has_owner: bool }
pub struct FadeSlot {
    pub active: bool, pub duration: f32, pub effect: Option<FadeEffect>,
    pub progress: f32, pub model: Option<FadeModel>, pub removed: u32,
}
pub fn update_fades_00618090(
    slots: &mut [FadeSlot; 3], frame_time: f32, frame_divisor: f32, counter: &mut u8,
    events: &mut Vec<&'static str>,
) {
    events.push("ctx13");
    for slot in slots.iter_mut() {
        if slot.effect.is_some() {
            if slot.active {
                if slot.progress < 1.0 {
                    let frame = frame_time / frame_divisor;
                    let progress = slot.progress + frame / slot.duration;
                    slot.progress = progress;
                    if progress > 1.0 { slot.progress = 1.0; }
                    if let Some(m) = &mut slot.model { m.opacity = slot.progress; }
                }
            } else if slot.progress <= 0.0 {
                if slot.effect.as_ref().map(|e| e.has_owner).unwrap_or(false) { slot.removed += 1; }
                slot.progress = 0.0;
                slot.effect = None;
            } else {
                if *counter != 0 { *counter -= 1; } else {
                    let frame = frame_time / frame_divisor;
                    slot.progress -= frame / slot.duration;
                }
                if slot.progress < 0.0 { slot.progress = 0.0; }
                if let Some(m) = &mut slot.model { m.opacity = slot.progress; }
            }
        }
    }
    events.push("ctx_restore");
}

// 0x006181f0: フェード用四角形の生成。既存ノードが非アクティブなら既存設定シームを呼んでから生成へ進む (原典は復帰しない)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec3 { pub x: f32, pub y: f32, pub z: f32 }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Vec2 { pub x: f32, pub y: f32 }
pub struct FadeEntry {
    pub has_node: bool, pub active: bool, pub name: String, pub root_a: bool,
    pub duration: f32, pub alpha: f32, pub has_property: bool,
}
pub struct FadeWorld {
    pub entries: Vec<FadeEntry>,
    pub global_counter: u8,
    pub events: Vec<String>,
    pub last_vertices: Vec<Vec3>, pub last_uv: Vec<Vec2>, pub last_indices: Vec<u16>,
    pub last_opacity: f32,
}
pub fn create_fade_006181f0(
    w: &mut FadeWorld, index: usize, duration: f32, instant: bool,
    global_a: f32, global_b: f32, global_scale: f32,
) {
    w.events.push("ctx13".into());
    if w.entries[index].has_node {
        if !w.entries[index].active { w.events.push("setup_existing".into()); } else { w.events.push("ctx_restore".into()); return; }
    }
    let half_w = global_a * global_scale;
    let half_h = global_b * global_scale;
    w.last_vertices = vec![
        Vec3 { x: -half_w, y: 0.0, z: half_h }, Vec3 { x: -half_w, y: 0.0, z: -half_h },
        Vec3 { x: half_w, y: 0.0, z: half_h }, Vec3 { x: half_w, y: 0.0, z: -half_h },
    ];
    w.last_uv = vec![Vec2 { x: 0.0, y: 0.0 }, Vec2 { x: 0.0, y: 1.0 }, Vec2 { x: 1.0, y: 0.0 }, Vec2 { x: 1.0, y: 1.0 }];
    w.last_indices = vec![0, 1, 2, 2, 1, 3];
    w.events.push("alloc48".into()); w.events.push("alloc32".into()); w.events.push("alloc12".into());
    w.events.push("new_node".into());
    w.events.push(format!("set_name:{}", w.entries[index].name));
    w.events.push("alpha_blending_true".into());
    w.events.push("attach_alpha".into());
    w.events.push("new_shape".into());
    w.events.push("attach_shape".into());
    w.events.push("set_shape_name".into());
    w.events.push("load_texture".into());
    let mut opacity = 0.0f32;
    if instant || duration == 0.0 { opacity = 1.0; w.global_counter = 3; }
    w.last_opacity = opacity;
    w.events.push("new_material".into());
    w.events.push("material_alpha_mode3".into());
    w.entries[index].has_property = true;
    w.events.push("update_shape".into());
    w.events.push("renderer_copy".into());
    let root = if w.entries[index].root_a { "first" } else { "second" };
    w.events.push(format!("attach_to_{}", root));
    w.events.push("root_update".into());
    w.events.push("filter_init".into());
    w.events.push("root_update_filter".into());
    w.entries[index].duration = duration;
    w.entries[index].alpha = opacity;
    w.entries[index].active = !instant;
    w.entries[index].has_node = true;
    w.events.push("ctx_restore".into());
}

// 0x00613d20: 未完了かつノードがある場合だけプロパティを確定させる。
pub struct PropState { pub flags: u32, pub scratch38: u8, pub f0: f32, pub f4: f32, pub f8: f32 }
pub struct TailState { pub byte38: u8, pub byte39: u8, pub flag_calls: Vec<u32> }
pub struct FinalizeNode { pub prop: PropState, pub tail: TailState }
pub struct FinalizeOwner { pub done: bool, pub node: Option<FinalizeNode>, pub events: Vec<String> }
pub fn finalize_00613d20(o: &mut FinalizeOwner) {
    if !o.done && o.node.is_some() {
        let node = o.node.as_mut().unwrap();
        if node.prop.flags & 2 == 0 { node.prop.scratch38 = 0; }
        node.prop.flags |= 2;
        node.prop.f0 = 0.0; node.prop.f4 = 0.0; node.prop.f8 = 1.0;
        o.events.push("update_node".into());
        o.events.push("list_assign_prop".into());
        node.tail.byte38 = 0;
        node.tail.flag_calls.push(0x4000);
        node.tail.byte39 = 1;
        o.events.push("renderer_call".into());
        o.events.push("renderer_refresh".into());
        o.done = true;
    }
}

// 0x00611470: 2 つの保持者が異なる場合に新しいプロパティ物体を取り付けて描画する。
pub struct RenderNode {
    pub flags24: u32, pub flags20: u32, pub scratch38: u8, pub field58: i32,
    pub render_result: Option<Box<RenderNode>>,
}
pub struct Holder {
    pub events: Vec<String>, pub inner_from: Option<i32>,
    pub tail38: u8, pub tail39: u8, pub tail_flag_calls: Vec<u32>,
}
pub struct AttachOwner {
    pub flag16: u8, pub a: Option<usize>, pub b: Option<usize>, pub sub_calls: Vec<i32>,
}
pub fn attach_and_render_00611470(
    o: &mut AttachOwner, holder: &mut Holder, mut node: RenderNode,
    lookup: &mut dyn FnMut(i32) -> i32,
    measure: &mut dyn FnMut(&RenderNode) -> i32,
    events: &mut Vec<String>,
) {
    if o.flag16 != 0 && (o.a.is_none() || o.b.is_none() || o.a == o.b) { return; }
    if o.a.is_none() { return; }
    events.push("set_mode0".into());
    let mut obj_flags: u16 = 0xec;
    obj_flags &= 0xf3fe;
    obj_flags |= 0x1200;
    let obj_byte: u8 = 0x80;
    events.push(format!("new_obj:{:x}:{:x}", obj_flags, obj_byte));
    events.push("attach_obj".into());
    events.push("get_prop3".into());
    if node.flags24 & 4 == 0 { node.scratch38 = 0; }
    node.flags24 |= 4;
    if node.flags24 & 2 != 0 { node.scratch38 = 0; }
    node.flags24 &= !2;
    if node.flags20 & 1 != 0 { node.scratch38 = 0; }
    node.flags20 &= !1;
    events.push("render".into());
    let mut final_node = node;
    if let Some(result) = final_node.render_result.take() {
        events.push("set_mode3".into());
        events.push("attach_result".into());
        final_node = *result;
    }
    holder.inner_from = Some(lookup(final_node.field58));
    events.push("refresh".into());
    events.push("update_local".into());
    o.sub_calls.push(0);
    holder.tail38 = 0;
    holder.tail_flag_calls.push(0x4000);
    holder.tail39 = 1;
    let m = measure(&final_node);
    events.push(format!("manager_render:{}", m));
    events.push("manager_refresh".into());
    o.flag16 = 1;
}
