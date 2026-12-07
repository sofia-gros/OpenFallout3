//! 第一群その4: ノード移動・再生停止・統計タイル・角度比較等の本体群。

/// 0x006976b0: 空のデストラクタ（本体なし）。
pub fn destroy_leaf_shader() {}

/// 位置を持つノード。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodePos {
    pub translate: [f32; 3],
}

/// 0x0069d780: ノードが存在すれば位置を代入してから更新を適用する。
pub fn move_node(node: &mut Option<NodePos>, pos: [f32; 3], apply: &mut dyn FnMut()) {
    if let Some(n) = node {
        n.translate = pos;
        apply();
    }
}

/// 再生集合の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaySet {
    pub first_playing: bool,
    pub second_playing: bool,
}

/// 0x0069e940: 両方の再生中フラグを落とし、順に停止し、大域値を 0 にする。
pub fn stop_both_players(set: &mut PlaySet, log: &mut dyn FnMut(&'static str), global: &mut i32) {
    set.first_playing = false;
    set.second_playing = false;
    log("stop_first");
    log("stop_second");
    *global = 0;
}

/// 0x006975f0: 大域呼び出し 5 の後、処理オブジェクトの3呼び出しと自オブジェクトの
/// 2つの仮想呼び出しを順に行い、最後にフラグを落とす。
pub fn close_process_menu(log: &mut dyn FnMut(&'static str), flag: &mut bool) {
    log("global5");
    log("v92");
    log("v281_1");
    log("v280");
    log("v10");
    log("v9");
    *flag = false;
}

/// 統計タイル（内容は seam 側）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct StatTile;

/// 0x00684530: タイルが存在すれば基準値を表示し、現在値と等しければ 0.0、
/// 異なれば 1.0 と増減マーカー（seam 文字列）を表示し、親タイルにも 1.0 を出す。
/// id は呼び出し側識別子の seam（本下書きでは 0 固定で seam へ渡す）。
pub fn update_stat_tile(
    id: i32,
    tile: &mut Option<StatTile>,
    base_of: &mut dyn FnMut(i32) -> i32,
    current_of: &mut dyn FnMut(i32) -> i32,
    set_value: &mut dyn FnMut(i32, f32),
    set_text: &mut dyn FnMut(i32, &str),
) {
    if tile.is_some() {
        let base = base_of(id);
        let current = current_of(id);
        set_value(0x1005, base as f32);
        if current == base {
            set_value(0x1004, 0.0);
        } else {
            set_value(0x1004, 1.0);
            let marker = if base > current { "up" } else { "down" };
            set_text(0x1006, marker);
            set_value(0x1004, 1.0); // 親タイル側
        }
    }
}

/// 0x00680e90: メニューとその子が存在しなければ何もしない。子へ問い合わせ、
/// フラグ bit0 と非0応答が揃えばコード 1 の処理、そうでなければ後処理へ進む。
pub fn a11_check(
    menu: Option<(bool, i32)>,
    probe: &mut dyn FnMut() -> u8,
    action: &mut dyn FnMut(i32),
    fallback: &mut dyn FnMut(),
) {
    let Some((child_present, flags)) = menu else {
        return;
    };
    if !child_present {
        return;
    }
    let v = probe();
    if (flags & 1) != 0 && v != 0 {
        action(1);
        return;
    }
    fallback();
}

/// 種別を持つ鎖要素。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct KindNode {
    pub empty: bool,
    pub kind: i32,
}

/// 0x0068b6a0: 所有者が存在しゲートが開いていれば鎖を辿り、
/// 種別が一致する要素の処理を呼んで true を返す。
pub fn find_and_call(
    present: bool,
    blocked: bool,
    nodes: &[KindNode],
    kind: i32,
    call: &mut dyn FnMut(),
) -> bool {
    if present && !blocked {
        for node in nodes {
            if node.empty {
                break;
            }
            if node.kind == kind {
                call();
                return true;
            }
        }
    }
    false
}

/// 0x0068d700: 視線角と2対象への角度 seam から、折り返し済み絶対角を比較する。
/// 戻り値: 前者が近ければ -1、後者が近ければ 1、同等なら 0。
#[allow(clippy::too_many_arguments)]
pub fn compare_target_angles(
    player: [f32; 2],
    view: f32,
    // 角度スケール定数は倍精度格納 (バイナリの格納幅に合わせる)
    scale: f64,
    wrap_threshold: f32,
    wrap_full: f32,
    angle_a: &mut dyn FnMut([f32; 2]) -> f32,
    angle_b: &mut dyn FnMut([f32; 2]) -> f32,
) -> i32 {
    let view_angle = ((view as f64) * scale) as f32;
    let mut horizontal = angle_a(player);
    let mut vertical = angle_b(player);
    let mut angle = (view_angle - horizontal).abs();
    horizontal = (if angle > wrap_threshold { wrap_full - angle } else { angle }).abs();
    angle = (view_angle - vertical).abs();
    vertical = (if angle > wrap_threshold { wrap_full - angle } else { angle }).abs();
    if horizontal < vertical {
        -1
    } else if vertical < horizontal {
        1
    } else {
        0
    }
}
