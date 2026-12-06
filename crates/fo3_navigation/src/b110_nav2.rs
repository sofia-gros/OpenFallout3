//! B110 結果レコード構築の下書き。
//! 正典トレースの計算順序をそのまま写す。検証は後段フェーズ。

use crate::b110_geom::Pt3;

/// 台帳 G013:65 — 結果レコードへの代入と距離（0.75 倍）。
pub struct ResultRecord {
    pub point: Pt3,
    pub field0c: i32,
    pub field10: i32,
    pub distance: f32,
}

/// 台帳 G013:65 本体。
pub fn fill_result_record(result: &mut ResultRecord, point: Pt3, origin: Pt3, a: i32, b: i32) {
    result.point = point;
    result.field0c = a;
    result.field10 = b;
    let delta = Pt3::new(point.x - origin.x, point.y - origin.y, point.z - origin.z);
    result.distance = (delta.x * delta.x + delta.y * delta.y + delta.z * delta.z).sqrt() * 0.75;
}

/// 台帳 G013:209 — 同種の距離つきレコード代入。rate は未特定定数のシーム。
pub fn fill_distance_record(
    item_pos: Pt3,
    origin_pos: Pt3,
    rate: f32,
) -> f32 {
    let d = Pt3::new(
        item_pos.x - origin_pos.x,
        item_pos.y - origin_pos.y,
        item_pos.z - origin_pos.z,
    );
    let sq = d.y * d.y + d.x * d.x + d.z * d.z;
    let len = (sq as f64).sqrt() as f32;
    len * rate
}

/// 台帳 G013:169 — 目的地レコードの構築。中心取得はシーム、距離は flag で切替。
pub struct DestRecord {
    pub mesh_index: u16,
    pub pos: Pt3,
    pub dist: f32,
}

/// 台帳 G013:169 本体。d は距離計算用の差分ベクトル（シーム入力）。
pub fn build_dest_record(
    index: u16,
    center: Pt3,
    flag: bool,
    d: Pt3,
) -> DestRecord {
    let mut rec = DestRecord {
        mesh_index: index,
        pos: center,
        dist: 0.0,
    };
    if flag {
        let res = d.y * d.y + d.x * d.x;
        rec.dist = res.sqrt();
    } else {
        rec.dist = 0.0;
    }
    rec
}

