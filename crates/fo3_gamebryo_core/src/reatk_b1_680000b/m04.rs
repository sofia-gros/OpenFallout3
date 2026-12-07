//! m04: ノード値更新・マップ幾何・描画フラッシュ・選択比較群。
use crate::reatk_b1_680000b::Log;

/// 0x00689260: ルートがあれば unkAC を 0–100 区間から 0–1 へ線形変換して
/// ノードの trait 13 へ書き、経過時間（ms/1000）付きで更新する。
/// 戻り値は (trait番号, 値, 時刻秒)。
pub fn node_value_689260(root_present: bool, unk_ac: f32, time_ms: u32, log: &mut Log) -> Option<(i32, f32, f32)> {
    if !root_present {
        return None;
    }
    let (old_low, new_low) = (0.0f64, 0.0f64);
    // 変換・除算は倍精度で行い、格納点でのみ単精度へ丸める
    let value = (((unk_ac as f64 - old_low) / (100.0 - old_low)) * (1.0 - new_low) + new_low) as f32;
    log.push("set_value13");
    // 時刻は符号なし整数を倍精度へ正確に変換してから 1000 で割る
    let time = ((time_ms as f64) / 1000.0) as f32;
    log.push("update_node");
    Some((13, value, time))
}

/// マップ幾何の seam 入力（中心／フレームのワールド座標）。
#[derive(Clone, Copy)]
pub struct MapGeom {
    pub center: Option<(f32, f32, f32)>,
    pub frame: Option<(f32, f32, f32)>,
    pub scale_x: f32,
    pub scale_y: f32,
}

/// 中心・半径の共通計算（00689380／00689650 共有）。
/// 射影は seam。ノードが揃わなければ (800, 475, 325)。
fn center_radius(g: &MapGeom, project: &mut dyn FnMut((f32, f32, f32)) -> (f32, f32)) -> (i32, i32, i32) {
    if let (Some(c), Some(f)) = (g.center, g.frame) {
        let mut p1 = project(c);
        let mut p2 = project(f);
        p1.0 *= g.scale_x;
        p1.1 = (1.0 - p1.1) * g.scale_y;
        p2.0 *= g.scale_x;
        p2.1 = (1.0 - p2.1) * g.scale_y;
        let d = (p1.0 - p2.0, p1.1 - p2.1);
        let radius = (d.0 * d.0 + d.1 * d.1).sqrt() as i32;
        (p1.0 as i32, p1.1 as i32, radius)
    } else {
        (800, 475, 325)
    }
}

/// 0x00689380: 点 (x,y) を中心・半径の円内へクランプし、タイル trait 0xfa1/0xfa2 へ書く位置を返す。
pub fn map_clamp_689380(
    g: &MapGeom,
    project: &mut dyn FnMut((f32, f32, f32)) -> (f32, f32),
    x: i32,
    y: i32,
) -> (f32, f32) {
    let (cx, cy, radius) = center_radius(g, project);
    let mut off = ((x - cx) as f32, (y - cy) as f32);
    let len = (off.0 * off.0 + off.1 * off.1).sqrt();
    if len > radius as f32 {
        off = (off.0 / len, off.1 / len);
        off = (off.0 * radius as f32, off.1 * radius as f32);
    }
    (cx as f32 + off.0, cy as f32 + off.1)
}

/// 0x00689650: グローバル条件で即 true。カーソル位置の中心からの距離が半径以下か返す。
pub fn map_inside_689650(
    g: &MapGeom,
    project: &mut dyn FnMut((f32, f32, f32)) -> (f32, f32),
    g28: bool,
    gcac: bool,
    cur2c: f32,
    cur34: f32,
) -> bool {
    if g28 && !gcac {
        return true;
    }
    let (cx, cy, radius) = center_radius(g, project);
    // オフセットの和は倍精度 (拡張精度) で計算してから切り捨てる
    let off = (
        (((g.scale_x as f64 * 0.5 + cur2c as f64) as i32) - cx) as f32,
        (((g.scale_y as f64 - (g.scale_y as f64 * 0.5 + cur34 as f64)) as i32) - cy) as f32,
    );
    (off.0 * off.0 + off.1 * off.1).sqrt() <= radius as f32
}

/// 0x00689910: 両グローバルが無ければ何もしない。レンダラ状態に応じ
/// フラッシュし、アキュムレータへカメラを積んで2回描画する。
pub fn render_flush_689910(a_present: bool, b_present: bool, r_mode: u32, r_m208: u32, log: &mut Log) {
    if !a_present || !b_present {
        return;
    }
    if (r_mode == 1 || r_mode == 2) && r_m208 == 1 {
        log.push("vf188");
    }
    log.push("accum_begin");
    log.push("attach_cam");
    log.push("aef280_ab");
    log.push("aef470_a");
    log.push("clear_flag");
    log.push("aef280_c");
    log.push("aef470_a2");
    log.push("sp_clear");
    log.push("aad3d0");
}

/// 0x00689c10: 描画対象の後片付け。最後に3グローバルを 0 へ戻す（戻り値は全て false）。
pub fn teardown_689c10(log: &mut Log) -> (bool, bool, bool) {
    for name in ["vf58_a", "vf58_b", "ae39b0_a", "ae39b0_b", "call_77f550", "call_827ac0", "call_8268a0"] {
        log.push(name);
    }
    (false, false, false)
}

/// リスト項目: (次要素あり, 対象位置)。
pub type SelEntry = (bool, Option<(f32, f32)>);

/// 0x00689d00: 2つの射影リストを走査し、第1リストの最近接距離より
/// 第2リストに近い点があれば 1、無ければ -1、選択グローバル無しは 0。
/// カメラが無ければ両ループとも回らず -1 (カメラ存在は seam 入力)。
#[allow(clippy::too_many_arguments)]
pub fn selection_compare_689d00(
    sel_present: bool,
    camera_present: bool,
    source: (f32, f32),
    scale_x: f32,
    scale_y: f32,
    closest_init: f32,
    first: &[SelEntry],
    second: &[SelEntry],
    project: &mut dyn FnMut((f32, f32)) -> (f32, f32),
) -> i32 {
    if !sel_present {
        return 0;
    }
    // 正規化は倍精度で割ってから単精度へ丸める
    let src = (
        ((source.0 as f64) / (scale_x as f64)) as f32,
        ((source.1 as f64) / (scale_y as f64)) as f32,
    );
    let mut closest = closest_init;
    let mut i = 0;
    // カメラが無ければ両ループとも回らない (第2ループも入らず -1)
    while camera_present && i < first.len() && (first[i].0 || first[i].1.is_some()) {
        let pos = first[i].1.unwrap_or((0.0, 0.0));
        let mut p = project(pos);
        p.1 = 1.0 - p.1;
        let d = (p.0 - src.0, p.1 - src.1);
        let dist = (d.0 * d.0 + d.1 * d.1).sqrt();
        if dist < closest {
            closest = dist;
        }
        i += 1;
    }
    if camera_present {
        let mut j = 0;
        loop {
            if j >= second.len() || (!second[j].0 && second[j].1.is_none()) {
                break;
            }
            let pos = second[j].1.unwrap_or((0.0, 0.0));
            let mut p = project(pos);
            p.1 = 1.0 - p.1;
            let d = (p.0 - src.0, p.1 - src.1);
            let dist = (d.0 * d.0 + d.1 * d.1).sqrt();
            if dist < closest {
                return 1;
            }
            j += 1;
        }
    }
    -1
}
