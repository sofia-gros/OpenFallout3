//! d01: 0x00479030, 0x0046cae0, 0x0047b2f0 の下書き。
//! 未同定の呼び出し先・全域値は named seam（クロージャ／引数）として差し込む。

// ---------- 0x00479030: ソーステクスチャ再読み込みの木走査 ----------

/// テクスチャ。型照合は RTTI チェーン（自身→基底…）のトークン列で表す。
#[derive(Clone, Debug)]
pub struct Texture {
    /// RTTI チェーン（先頭が自身の型トークン）。
    pub rtti_chain: Vec<usize>,
    /// ファイル名。
    pub file_name: String,
}

/// テクスチャプロパティ。textures[index][slot]（slot は 0..6）。
#[derive(Clone, Debug)]
pub struct TexProp {
    /// プロパティ種別値（対象判定は 7..=11）。
    pub prop_type: i32,
    /// マップ数。
    pub map_count: usize,
    /// テクスチャ表。
    pub textures: Vec<Vec<Option<Texture>>>,
}

/// 走査対象オブジェクト。children が None の場合はノードではない。
#[derive(Clone, Debug)]
pub struct AvObject {
    /// 種別 3 のプロパティ取得結果。
    pub property3: Option<TexProp>,
    /// 子ノード列（ノードの場合のみ）。
    pub children: Option<Vec<AvObject>>,
}

/// 型チェーンに target が含まれれば真。対象が None なら偽（原典の走査順序どおり）。
fn is_kind_of(target: usize, tex: Option<&Texture>) -> bool {
    match tex {
        None => false,
        Some(t) => {
            for token in &t.rtti_chain {
                if *token == target {
                    return true;
                }
            }
            false
        }
    }
}

/// 0x00479030: テクスチャプロパティの全マップ×全スロットを走査し、
/// ソーステクスチャならパス変換 seam→読み込み seam の順で差し替えを試み、
/// その後子ノードへ再帰する。1件でも差し替えたら真。
/// パス変換 seam: None は変換失敗、Some("") は変換後の先頭文字が 0 の場合を表す
/// （原典の固定長 260 バッファ＋先頭文字チェックに対応）。
pub fn refresh_source_textures(
    obj: &mut AvObject,
    source_rtti: usize,
    convert: &mut dyn FnMut(&str) -> Option<String>,
    load: &mut dyn FnMut(&str) -> Option<Texture>,
) -> bool {
    let mut changed = false;
    if let Some(prop) = &mut obj.property3 {
        if prop.prop_type >= 7 && prop.prop_type <= 11 {
            let count = prop.map_count;
            for i in 0..count {
                for slot in 0..6usize {
                    let current = prop
                        .textures
                        .get(i)
                        .and_then(|row| row.get(slot))
                        .cloned()
                        .flatten();
                    if !is_kind_of(source_rtti, current.as_ref()) {
                        continue;
                    }
                    let name = current.unwrap().file_name;
                    if let Some(path) = convert(&name) {
                        if !path.is_empty() {
                            if let Some(loaded) = load(&path) {
                                if let Some(row) = prop.textures.get_mut(i) {
                                    if let Some(cell) = row.get_mut(slot) {
                                        *cell = Some(loaded);
                                    }
                                }
                                changed = true;
                            }
                        }
                    }
                }
            }
        }
    }
    if let Some(children) = &mut obj.children {
        let n = children.len();
        for i in 0..n {
            if refresh_source_textures(&mut children[i], source_rtti, convert, load) {
                changed = true;
            }
        }
    }
    changed
}

// ---------- 0x0046cae0: デバッグボックス寸法の設定 ----------

/// 3次元点。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Point3 {
    /// x 成分。
    pub x: f32,
    /// y 成分。
    pub y: f32,
    /// z 成分。
    pub z: f32,
}

/// ジオメトリデータ。notify は更新通知 seam の記録。
#[derive(Clone, Debug, Default)]
pub struct GeometryData {
    /// 頂点列。
    pub vertices: Vec<Point3>,
    /// 通知 seam に渡されたフラグ列。
    pub notify_log: Vec<u32>,
    /// 境界中心。
    pub bound_center: Point3,
    /// 境界半径。
    pub bound_radius: f32,
}

/// メッシュノード。refresh_count は再計算 seam の呼び出し回数。
#[derive(Clone, Debug, Default)]
pub struct DebugNodeBox {
    /// ジオメトリデータ。
    pub data: GeometryData,
    /// 再計算 seam の呼び出し回数。
    pub refresh_count: usize,
}

/// ルートノード。呼び出し順序を log に記録する。
#[derive(Clone, Debug, Default)]
pub struct RootNode {
    /// 呼び出し順序の記録。
    pub log: Vec<&'static str>,
    /// 上向き更新 seam の呼び出し回数。
    pub upward_calls: usize,
}

/// デバッグボックス。
#[derive(Clone, Debug, Default)]
pub struct DebugBox {
    /// 現在の広がり。
    pub extents: Point3,
    /// 第1メッシュ。
    pub mesh24: Option<DebugNodeBox>,
    /// 第2メッシュ。
    pub mesh28: Option<DebugNodeBox>,
    /// ルートノード。
    pub root: Option<RootNode>,
}

/// 更新パラメータ（生成時は時刻 0・全フラグ偽）。
#[derive(Clone, Copy, Debug, Default)]
pub struct DebugUpdate {
    /// 時刻。
    pub time: f32,
    /// 更新フラグ列。
    pub flags: [bool; 5],
}

/// 0x0046cae0: 寸法の x/z を絶対値化し y を 0 にして広がりへコピー、
/// 両メッシュの頂点を書き換えて通知し、ルートがあれば境界と更新列を実行する。
/// 境界半径の比較は「書き換え後の寸法」で評価する原典トレースをそのまま踏襲する。
/// ルート有りの分岐では原典は第1メッシュを無条件に参照する（不在は未定義動作のため、
/// ここでは存在する場合のみ境界を設定する。記録のみ）。
pub fn set_box_dimensions(b: &mut DebugBox, dimensions: &mut Point3, global_center: Point3) {
    dimensions.x = dimensions.x.abs();
    dimensions.y = 0.0;
    dimensions.z = dimensions.z.abs();
    b.extents = *dimensions;
    let e = b.extents;
    if let Some(mesh) = &mut b.mesh24 {
        mesh.data.vertices = vec![
            Point3 { x: -e.x, y: e.y, z: e.z },
            Point3 { x: e.x, y: e.y, z: e.z },
            Point3 { x: e.x, y: -e.y, z: e.z },
            Point3 { x: -e.x, y: -e.y, z: e.z },
            Point3 { x: -e.x, y: e.y, z: -e.z },
            Point3 { x: e.x, y: e.y, z: -e.z },
            Point3 { x: e.x, y: -e.y, z: -e.z },
            Point3 { x: -e.x, y: -e.y, z: -e.z },
        ];
        mesh.data.notify_log.push(1);
    }
    if let Some(mesh) = &mut b.mesh28 {
        let c0 = Point3 { x: -e.x, y: e.y, z: e.z };
        let c1 = Point3 { x: e.x, y: e.y, z: e.z };
        let c2 = Point3 { x: e.x, y: -e.y, z: e.z };
        let c3 = Point3 { x: -e.x, y: -e.y, z: e.z };
        let c4 = Point3 { x: -e.x, y: e.y, z: -e.z };
        let c5 = Point3 { x: -e.x, y: -e.y, z: -e.z };
        let c6 = Point3 { x: e.x, y: -e.y, z: -e.z };
        let c7 = Point3 { x: e.x, y: e.y, z: -e.z };
        mesh.data.vertices = vec![
            c0, c1, c2, c3, c0, c4, c5, c6, c7, c4, c3, c5, c1, c7, c2, c6,
        ];
        mesh.data.notify_log.push(1);
    }
    let update = DebugUpdate::default();
    if b.root.is_some() {
        let mut radius = dimensions.x;
        if dimensions.y > dimensions.x && dimensions.y > dimensions.z {
            radius = dimensions.y;
        }
        if dimensions.z > dimensions.y && dimensions.z > dimensions.x {
            radius = dimensions.z;
        }
        if let Some(mesh) = &mut b.mesh24 {
            mesh.data.bound_center = global_center;
            mesh.data.bound_radius = radius;
        }
        let root = b.root.as_mut().unwrap();
        root.log.push("update_geometry");
        let _ = update;
        root.log.push("update_downward");
        if let Some(mesh) = &mut b.mesh24 {
            mesh.refresh_count += 1;
        }
        b.root.as_mut().unwrap().upward_calls += 1;
    }
}

// ---------- 0x0047b2f0: 全域フラグで分岐する更新 ----------

/// 巨大な全域状態。0x000..0x5A8 は 4 バイト語 362 個、0x5A8 はバイト、
/// 0x5A9 はフラグ。
pub struct GameStateBig {
    /// 4 バイト語列。
    pub words: [i32; 362],
    /// オフセット 0x5A8 のバイト。
    pub byte5a8: u8,
    /// オフセット 0x5A9 のフラグ。
    pub flag5a9: bool,
}

impl Default for GameStateBig {
    fn default() -> Self {
        Self { words: [0; 362], byte5a8: 0, flag5a9: false }
    }
}

/// 0x0047b2f0: 先に first seam を呼び、全域フラグが真なら second seam を呼ぶ。
pub fn updater_tick(
    state: &GameStateBig,
    first: &mut dyn FnMut(),
    second: &mut dyn FnMut(),
) {
    first();
    if state.flag5a9 {
        second();
    }
}
