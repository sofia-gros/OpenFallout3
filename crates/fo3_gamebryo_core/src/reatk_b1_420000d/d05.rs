//! d05: カリング結果リセットの下書き。
//! 根拠: 原典本体 0x00436b40 の計算トレース。

/// マルチバウンドノードモデル。
#[derive(Clone)]
pub struct MbNode {
    pub id: u32,
    pub is_terrain: bool,
}

/// ノードの子リストモデル。
#[derive(Clone)]
pub struct NodeList {
    pub items: Vec<Option<MbNode>>,
}

/// グリッドセルモデル。
#[derive(Clone)]
pub struct GridCell {
    pub child7: Option<NodeList>,
    pub child2: Option<NodeList>,
}

/// ポータルモデル。
#[derive(Clone)]
pub struct Portal {
    pub id: u32,
    pub has_property: bool,
}

/// 部屋モデル。
#[derive(Clone)]
pub struct Room {
    pub id: u32,
    pub portals: Vec<Option<Portal>>,
    pub occluders: Vec<Option<u32>>,
}

/// 水要素モデル。
#[derive(Clone)]
pub struct WaterItem {
    pub first_child: Option<u32>,
    pub is_kind: bool,
}

/// 0x00436b40 の世界モデル。
pub struct CullWorld {
    /// 内部セル（あればその子 7 のみが対象）。
    pub interior: Option<NodeList>,
    /// 地形マネージャの有無。
    pub terrain_present: bool,
    /// グリッド範囲（両軸共通の上限）。
    pub grid_extent: u32,
    /// グリッドセル列（x * extent + y の順）。
    pub grid_cells: Vec<Option<GridCell>>,
    /// スロット 6 のノード。
    pub slot6_node: Option<NodeList>,
    /// ポータルグラフの有無。
    pub portal_graph: bool,
    pub occluders: Vec<Option<u32>>,
    pub rooms: Vec<Option<Room>>,
    pub water_groups: Option<Vec<Vec<WaterItem>>>,
    pub water_default: Option<Vec<WaterItem>>,
    pub events: Vec<String>,
}

fn cull_list(w: &mut CullWorld, node: &NodeList, reset: bool) {
    for item in &node.items {
        if let Some(n) = item {
            if reset {
                w.events.push(format!("reset_mb:{}", n.id));
            }
            w.events.push(format!("cull0:{}", n.id));
        }
    }
}

/// 0x00436b40: 全マルチバウンドのカリング結果をリセットする。
/// 注: 景観側の子 2 取得は原典では無条件にたどる（無い場合は未定義動作で
/// 一致対象外）。モデルでは存在する場合のみ処理する。
pub fn reset_cull_results(w: &mut CullWorld, landscape: bool, rooms_flag: bool) {
    if let Some(node) = w.interior.clone() {
        for item in &node.items {
            if let Some(n) = item {
                if !n.is_terrain {
                    w.events.push(format!("cull0:{}", n.id));
                }
            }
        }
    } else {
        if w.terrain_present {
            w.events.push("terrain_reset".to_string());
        }
        let extent = w.grid_extent;
        for x in 0..extent {
            for y in 0..extent {
                let idx = (x * extent + y) as usize;
                let cell = match w.grid_cells.get(idx) {
                    Some(Some(c)) => c.clone(),
                    _ => continue,
                };
                if let Some(node) = &cell.child7 {
                    cull_list(w, node, true);
                }
                if landscape {
                    if let Some(node) = &cell.child2 {
                        cull_list(w, node, false);
                    }
                }
            }
        }
    }
    if let Some(node) = w.slot6_node.clone() {
        cull_list(w, &node, false);
    }
    if w.portal_graph {
        let occ: Vec<u32> = w.occluders.iter().filter_map(|o| *o).collect();
        for id in occ {
            w.events.push(format!("occ_clear:{id}"));
        }
        if !w.rooms.is_empty() && rooms_flag {
            let rooms: Vec<Room> = w.rooms.iter().filter_map(|r| r.clone()).collect();
            for room in rooms {
                w.events.push(format!("reset_mb:{}", room.id));
                w.events.push(format!("room_cull3:{}", room.id));
                w.events.push(format!("room_frustum0:{}", room.id));
                for portal in room.portals.iter().flatten() {
                    w.events.push(format!("portal_clear:{}", portal.id));
                    if portal.has_property {
                        w.events.push(format!("prop_off:{}", portal.id));
                    }
                }
                for occ in room.occluders.iter().flatten() {
                    w.events.push(format!("occ_clear:{occ}"));
                }
            }
        }
    }
    if let Some(groups) = w.water_groups.clone() {
        for group in &groups {
            for item in group {
                if item.is_kind {
                    if let Some(c) = item.first_child {
                        w.events.push(format!("cull0:{c}"));
                    }
                }
            }
        }
    }
    if let Some(group) = w.water_default.clone() {
        for item in &group {
            if item.is_kind {
                if let Some(c) = item.first_child {
                    w.events.push(format!("cull0:{c}"));
                }
            }
        }
    }
}

#[cfg(test)]
#[path = "d05_tests.rs"]
mod tests;
