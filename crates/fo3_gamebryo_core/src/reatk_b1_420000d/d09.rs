//! d09: シーンオブジェクト収集の下書き。
//! 根拠: 原典本体 0x00437dc0 の計算トレース。
//! 注: グリッド経路の副ノード取得は原典ではワールド再読み後に無条件で
//! たどる（ワールドが無い場合は未定義動作で一致対象外）。モデルでは
//! 存在する場合のみ処理する。

/// シーンノードモデル。
#[derive(Clone)]
pub struct SceneNode {
    pub id: u32,
    pub children: Vec<Option<SceneNode>>,
    /// 省略判定（仮想スロット 0x104）の結果。
    pub skip: bool,
    /// 対象判定の結果。
    pub is_target: bool,
}

/// ワールドモデル（主ノードと副ノード）。
#[derive(Clone)]
pub struct WorldNode {
    pub primary: Option<SceneNode>,
    pub secondary: Option<SceneNode>,
}

/// グリッドセルモデル。
#[derive(Clone)]
pub struct GridCellW {
    pub world: Option<WorldNode>,
}

/// 状態モデル（選択中オブジェクトと候補）。
#[derive(Clone)]
pub struct StateModel {
    pub current: Option<u32>,
    pub candidates: Vec<Option<SceneNode>>,
    /// 照会テストを通過する id 列（シーム）。
    pub query_ok: Vec<u32>,
    /// 書き戻された選択。
    pub stored: Option<Option<u32>>,
}

/// 収集入力モデル。
pub struct CollectInput {
    pub pos: (f32, f32, f32),
    /// 回転行列の第 0 列。
    pub rot_col0: (f32, f32, f32),
    /// 到達距離 (+0xec)。
    pub reach: f32,
}

/// 0x00437dc0 の世界モデル。
pub struct CollectWorld {
    /// 現在のワールド参照 (+0x34 が指す先)。
    pub current_world: Option<WorldNode>,
    /// 地形ハンドラの有無 (+0x88 経由)。
    pub terrain_handler: bool,
    pub grid_extent: u32,
    pub grid_cells: Vec<Option<GridCellW>>,
    /// マネージャの子列。
    pub manager_children: Vec<Option<SceneNode>>,
    /// グループリンク列（外側リンクごとの参照シーン列）。
    pub groups: Vec<Vec<Option<SceneNode>>>,
    /// グループデータ先頭の参照シーン列。
    pub group_head: Vec<Option<SceneNode>>,
    pub state: Option<StateModel>,
    pub events: Vec<String>,
    pub collected: Vec<u32>,
}

fn collect(w: &mut CollectWorld, id: u32) {
    w.collected.push(id);
    w.events.push(format!("collect:{id}"));
}

fn collect_children(w: &mut CollectWorld, node: &SceneNode, skip_filter: bool) {
    for child in &node.children {
        if let Some(c) = child {
            if skip_filter && c.skip {
                continue;
            }
            collect(w, c.id);
        }
    }
}

fn collect_ref_scene(w: &mut CollectWorld, scene: &SceneNode) {
    if scene.is_target {
        if let Some(Some(first)) = scene.children.first() {
            collect(w, first.id);
        }
    }
}

/// 0x00437dc0: 入力位置に対するシーンオブジェクトを収集する。
pub fn collect_scene_objects(w: &mut CollectWorld, input: &CollectInput) {
    if let Some(world) = w.current_world.clone() {
        if let Some(node) = &world.primary {
            collect_children(w, node, true);
        }
    } else {
        if w.terrain_handler {
            w.events.push("terrain".to_string());
        }
        let extent = w.grid_extent;
        for x in 0..extent {
            for y in 0..extent {
                let idx = (x * extent + y) as usize;
                let cell = match w.grid_cells.get(idx) {
                    Some(Some(c)) => c.clone(),
                    _ => continue,
                };
                if let Some(world) = &cell.world {
                    if let Some(node) = &world.primary {
                        collect_children(w, node, false);
                    }
                    if let Some(node) = &world.secondary {
                        collect_children(w, node, false);
                    }
                }
            }
        }
    }
    if w.manager_children.len() > 6 {
        if let Some(holder) = w.manager_children[6].clone() {
            collect_children(w, &holder, false);
        }
    }
    if !w.groups.is_empty() || !w.group_head.is_empty() {
        let groups = w.groups.clone();
        for inner in &groups {
            for scene in inner.iter().flatten() {
                collect_ref_scene(w, scene);
            }
        }
        let head = w.group_head.clone();
        for scene in head.iter().flatten() {
            collect_ref_scene(w, scene);
        }
    }
    if let Some(mut st) = w.state.clone() {
        w.events.push("scratch_reset".to_string());
        let query = (
            input.rot_col0.0 * input.reach + input.pos.0,
            input.rot_col0.1 * input.reach + input.pos.1,
            input.rot_col0.2 * input.reach + input.pos.2,
        );
        let _ = query;
        let mut selected: Option<u32> = st.current;
        if let Some(id) = selected {
            if !st.query_ok.contains(&id) {
                selected = None;
            }
        }
        let mut first = true;
        if let Some(id) = selected {
            w.events.push(format!("test_sel:{id}:first=true"));
        } else {
            if !st.candidates.is_empty() {
                let candidates = st.candidates.clone();
                for obj in candidates.iter().flatten() {
                    if st.query_ok.contains(&obj.id) {
                        w.events.push(format!("test_sel:{}:first={first}", obj.id));
                        if selected.is_none() {
                            selected = Some(obj.id);
                            first = false;
                        }
                    }
                }
            }
            if selected.is_none() {
                w.events.push(format!("test_null:first={first}"));
            }
        }
        st.stored = Some(selected);
        w.state = Some(st);
    }
}

#[cfg(test)]
#[path = "d09_tests.rs"]
mod tests;
