//! 地形初期化/更新・LOD 設定構築・レコード生成・トグル再構築 (原典アドレスは証拠コメント)。

// 0x00613450: 有効で未初期化なら全エントリのノードを作り直し、初期化済みなら全体更新シームを呼ぶ。
pub struct TerrainEntry { pub capacity: u32, pub count: u32, pub node: Option<usize>, pub count_bytes: u32 }
pub struct TerrainOwner {
    pub enabled: bool, pub initialized: bool, pub entries: Vec<TerrainEntry>,
    pub events: Vec<String>, pub next_node: usize, pub scene_updates: u32,
}
pub fn init_terrain_00613450(o: &mut TerrainOwner) {
    o.events.push("scope37".into());
    if o.enabled && !o.initialized {
        for i in 0..o.entries.len() {
            let node = o.next_node; o.next_node += 1;
            o.events.push(format!("new_node:{}", o.entries[i].capacity));
            let old = o.entries[i].node;
            if old != Some(node) {
                if let Some(old_id) = old {
                    o.events.push(format!("decref:{}", old_id));
                    o.events.push(format!("maybe_delete:{}", old_id));
                }
                o.entries[i].node = Some(node);
                o.events.push(format!("incref:{}", node));
            }
            o.entries[i].count_bytes = o.entries[i].count * 4;
            o.events.push("new_property".into());
            o.events.push("build_property".into());
            o.events.push("attach_property".into());
            o.events.push("update_node_0_0".into());
            o.events.push("attach_stencil".into());
            o.events.push("attach_alpha".into());
            o.events.push("manager_add_true".into());
            o.events.push("refresh_node".into());
            o.events.push("update_node_u1".into());
            o.scene_updates += 1;
            o.events.push("update_scene_u2".into());
            o.events.push("set_bound".into());
            o.events.push("update_node_u3".into());
        }
        o.initialized = true;
    } else if o.enabled && o.initialized {
        o.events.push("refresh_all".into());
    }
    o.events.push("scope_restore".into());
}

// 0x00616e70: 地形ノードの再帰更新。
pub struct BlockState {
    pub first: bool, pub second: bool, pub third: bool,
    pub loaded: bool, pub attached: bool, pub lod_distance: f32,
    pub events: Vec<String>,
}
pub struct TerrainNode {
    pub level: u32, pub x: u16, pub y: u16,
    pub enabled: bool, pub preserve: bool, pub visible: u8, pub children_ready: u8,
    pub block: Option<BlockState>,
    pub children: Vec<Option<Box<TerrainNode>>>,
    pub has_second: bool, pub has_third: bool, pub has_parent: bool,
}
pub struct TerrainSeams {
    pub range_test: Box<dyn FnMut() -> bool>,
    pub preserve_flag: Box<dyn FnMut() -> bool>,
    pub children_ready: Box<dyn FnMut(&TerrainNode, i32) -> bool>,
    pub setting_value: Box<dyn FnMut() -> f32>,
    pub parent_ready: Box<dyn FnMut() -> bool>,
    pub world_check: Box<dyn FnMut(i32) -> bool>,
    pub world_differs: Box<dyn FnMut() -> bool>,
    pub self_check: Box<dyn FnMut() -> bool>,
    pub root_flags: u32,
    pub events: Vec<String>,
}
pub fn update_terrain_node_00616e70(n: &mut TerrainNode, max_level: u32, pos_in_range_ctx: bool, b: bool, seams: &mut TerrainSeams) {
    let _ = pos_in_range_ctx;
    seams.events.push("ctx35".into());
    let above = n.level > max_level;
    let in_range = (seams.range_test)();
    if in_range && n.preserve {
        if let Some(blk) = &mut n.block {
            if !blk.attached { blk.events.push("attach".into()); blk.attached = true; }
        }
    }
    if above || in_range {
        n.visible = 1;
        if (seams.preserve_flag)() && n.block.is_none() {
            seams.events.push("new_block".into());
            n.block = Some(BlockState { first: false, second: false, third: false, loaded: false, attached: false, lod_distance: 0.0, events: Vec::new() });
        }
        for c in n.children.iter_mut().flatten() {
            update_terrain_node_00616e70(c, max_level, pos_in_range_ctx, b, seams);
        }
        let has_block = n.block.is_some();
        if has_block && (seams.children_ready)(n, 1) {
            for c in n.children.iter_mut().flatten() {
                if let Some(cb) = &mut c.block {
                    if cb.loaded { cb.events.push("detach".into()); }
                }
            }
            release_blocks(n, 1, seams, false);
        }
        if (seams.children_ready)(n, 1) { n.children_ready = 1; }
    } else if n.enabled {
        let first_present = n.block.as_ref().map(|b| b.first).unwrap_or(false);
        n.visible = 0;
        if n.block.is_none() {
            seams.events.push("new_block".into());
            n.block = Some(BlockState { first: false, second: false, third: false, loaded: false, attached: false, lod_distance: 0.0, events: Vec::new() });
        } else {
            let (loaded, attached) = n.block.as_ref().map(|b| (b.loaded, b.attached)).unwrap();
            if loaded && attached && n.preserve {
                n.block.as_mut().unwrap().events.push("preserve_refresh".into());
            }
            if loaded && !attached && (!n.has_parent || (seams.parent_ready)()) {
                let blk = n.block.as_mut().unwrap();
                blk.events.push("attach".into()); blk.attached = true;
                blk.lod_distance = n.level as f32 * 0.25 * (seams.setting_value)();
                seams.root_flags &= !0x2000;
                seams.events.push("root_refresh_virtual".into());
                seams.root_flags |= 0x2000;
            }
        }
        let attached_now = n.block.as_ref().map(|b| b.attached).unwrap_or(false);
        if attached_now && n.children_ready != 0 {
            for c in n.children.iter_mut().flatten() {
                seams.events.push("child_hide1".into());
                let _ = c;
            }
            n.children_ready = 0;
        }
        if first_present && (seams.world_differs)() {
            if (seams.world_check)(1) && !(seams.world_check)(0) && (seams.self_check)() {
                seams.events.push("first_flag_or1".into());
            }
        }
        if b {
            if let Some(blk) = &n.block {
                if blk.second { seams.events.push("notify_second".into()); }
                if blk.third { seams.events.push("notify_third".into()); }
            }
        }
    }
    seams.events.push("ctx_restore".into());
}
fn release_blocks(n: &mut TerrainNode, flags: u32, seams: &mut TerrainSeams, manager_is_global: bool) {
    if n.enabled && n.block.is_some() && flags & 1 != 0 {
        if n.preserve && manager_is_global && flags != 7 {
            n.block.as_mut().unwrap().events.push("preserve_detach".into());
        } else {
            n.block = None;
            seams.events.push("block_destroyed_freed".into());
        }
    }
    if n.has_second && flags & 2 != 0 { n.has_second = false; seams.events.push("second_freed".into()); }
    if n.has_third && flags & 4 != 0 { n.has_third = false; seams.events.push("third_freed".into()); }
    if n.has_parent { seams.events.push("parent_children_ready_0".into()); }
}

// 0x006155c0: LOD 設定ファイルを読む構築子。
pub struct LodSettings {
    pub world_name: String, pub loaded: bool, pub settings: Option<(u16, u16, u32)>,
    pub version: u32, pub field18: u32, pub levels: u32,
    pub width: u16, pub height: u16, pub field14: u16, pub field16: u16, pub field24: u32,
    pub active: bool, pub has_root: bool, pub has_secondary: bool,
    pub root_bound_radius: f32, pub child_bound_radius: f32,
    pub global_nodes_created: u32, pub read_sizes: Vec<u32>, pub events: Vec<String>,
}
pub fn construct_lod_006155c0(
    world_name: &str, resource_found: bool, file_present: bool,
    values: &[u32; 8], manager_has_root: bool, global_a_present: bool,
) -> LodSettings {
    let mut s = LodSettings {
        world_name: world_name.into(), loaded: false, settings: None,
        version: 0, field18: 0, levels: 0, width: 0, height: 0, field14: 0, field16: 0, field24: 0,
        active: false, has_root: false, has_secondary: false,
        root_bound_radius: 0.0, child_bound_radius: 0.0, global_nodes_created: 0,
        read_sizes: Vec::new(), events: vec!["ctx34".into()],
    };
    s.events.push(format!("path:Data\\LODSettings\\{}.DLODSettings", world_name));
    if resource_found && file_present {
        let sizes = [4u32, 4, 4, 2, 2, 2, 2, 4];
        s.read_sizes = sizes.to_vec();
        s.version = values[0]; s.field18 = values[1]; s.levels = values[2];
        s.width = values[3] as u16; s.height = values[4] as u16;
        s.field14 = values[5] as u16; s.field16 = values[6] as u16; s.field24 = values[7];
        s.events.push("delete_file".into());
        s.settings = Some((s.width, s.height, s.levels));
        s.loaded = true;
    }
    if manager_has_root {
        s.has_root = true; s.has_secondary = true;
        s.events.push("ensure_bound_root".into());
        s.root_bound_radius = 1.0;
        s.events.push("ensure_bound_child".into());
        s.child_bound_radius = 1.0;
    }
    s.active = false;
    if !global_a_present && manager_has_root {
        s.global_nodes_created = 2;
        s.events.push("global_a_new_attach".into());
        s.events.push("global_b_new_attach".into());
    }
    s.events.push("ctx_restore".into());
    s
}

// 0x00614780: ready で未生成なら資源を取り付け、形状を 2 つ作り、登録する。
pub struct CreateRecord {
    pub ready: bool, pub created: bool, pub has_resource: bool, pub has_primary: bool,
    pub owner_flags: (bool, bool), pub shapes: u32, pub events: Vec<String>,
}
pub fn create_record_00614780(r: &mut CreateRecord, counter: &mut i32) {
    if r.ready && !r.created {
        *counter += 1;
        if r.has_resource {
            r.events.push("attach_resource".into());
            for _ in 0..2 {
                r.events.push("height_call".into());
                r.events.push("new_shape".into());
                r.events.push("assign_holder".into());
                r.events.push("new_wrap".into());
                r.events.push("holder_add_wrap".into());
                r.shapes += 1;
            }
        } else {
            r.events.push("attach_primary".into());
        }
        r.events.push("primary_refresh".into());
        r.events.push("primary_update_zero".into());
        r.events.push("toggle_false".into());
        r.events.push("manager_update_zero".into());
        r.events.push("finalize".into());
        r.events.push("register_self".into());
        r.created = true;
        if r.owner_flags.0 && r.owner_flags.1 { r.events.push("detach_self".into()); }
    }
}

// 0x00613a70: フラグが立つか引数が真なら、第三・第二スロットの順に再構築する。
pub struct ToggleRecord {
    pub tertiary: Option<u32>, pub secondary: Option<u32>,
    pub group2: Option<u32>, pub group: Option<u32>,
    pub res3_deleted: bool, pub res2_deleted: bool,
    pub events: Vec<String>,
}
pub fn toggle_record_00613a70(
    r: &mut ToggleRecord, global_flag: bool, param: bool,
    create: &mut dyn FnMut(u32, i32) -> Option<u32>,
    has_target: &mut dyn FnMut(u32) -> bool,
) {
    if global_flag || param {
        if let Some(item) = r.tertiary {
            r.group2 = create(item, 1);
            r.events.push("create_tertiary_flag1".into());
            r.res3_deleted = true;
            r.events.push("res3_reset_assign".into());
            if has_target(item) { r.events.push("activate_tertiary".into()); }
        }
        if let Some(item) = r.secondary {
            r.group = create(item, 0);
            r.events.push("create_secondary_flag0".into());
            r.res2_deleted = true;
            r.events.push("res2_reset_assign".into());
            if has_target(item) { r.events.push("activate_secondary".into()); }
        }
    }
}
