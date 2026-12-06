//! バッチ11: 状態バイト判定、リスト一掃、子生成、フリーカメラ更新など。

/// VA 0076dff0: 4 つのバイトのどれかが立っていれば対象を取得し、
/// そのバイトが 0x26 なら 1 を返す。それ以外は 0。
pub fn check_state_byte(
    bytes: [u8; 4],
    mut get_related: impl FnMut() -> Option<u8>,
) -> i32 {
    if bytes[0] != 0 || bytes[1] != 0 || bytes[2] != 0 || bytes[3] != 0 {
        if let Some(b) = get_related() {
            if b == 0x26 {
                return 1;
            }
        }
    }
    0
}

/// VA 00778a00: 大域リストの一掃。空なら戻る。
/// 各要素の値を引き、値があり確認が通れば次へ、値が無いか確認に落ちれば
/// （落ちた場合はフラグ第 0 ビットを落として適用してから）要素を取り除き先頭から再開する。
pub fn purge_global_list(
    items: &mut Vec<usize>,
    mut value_of: impl FnMut(usize) -> Option<usize>,
    mut check_value: impl FnMut(usize) -> bool,
    mut clear_value_flag: impl FnMut(usize),
    mut apply_value: impl FnMut(usize, i32, i32, i32),
) {
    if items.is_empty() {
        return;
    }
    let mut i = 0;
    while i < items.len() {
        let item = items[i];
        match value_of(item) {
            Some(v) => {
                if !check_value(v) {
                    clear_value_flag(v);
                    apply_value(v, 1, 1, 0);
                    items.remove(i);
                    if items.is_empty() {
                        break;
                    }
                    i = 0;
                } else {
                    i += 1;
                }
            }
            None => {
                items.remove(i);
                if items.is_empty() {
                    break;
                }
                i = 0;
            }
        }
    }
}

/// VA 0076db70: 子があれば (1) で呼び、その後に新しい子を生成して差し替える。
pub fn replace_child(
    child: &mut Option<usize>,
    self_token: usize,
    mut call_child: impl FnMut(usize, i32),
    mut create_child: impl FnMut(usize) -> usize,
) {
    if let Some(c) = *child {
        call_child(c, 1);
    }
    *child = Some(create_child(self_token));
}

/// VA 0076ef30 のカメラ状態。
#[derive(Default)]
pub struct FreeCameraState {
    pub yaw: f32,
    pub pitch: f32,
    pub pos: (f32, f32, f32),
    pub last_tick: u32,
}

/// VA 0076ef30 の行列（行優先 3x3）。
pub type Mat3 = [[f32; 3]; 3];

fn z_rotation(angle: f32) -> Mat3 {
    let (s, c) = (angle.sin(), angle.cos());
    [[c, s, 0.0], [-s, c, 0.0], [0.0, 0.0, 1.0]]
}

fn x_rotation(angle: f32) -> Mat3 {
    let (s, c) = (angle.sin(), angle.cos());
    [[1.0, 0.0, 0.0], [0.0, c, s], [0.0, -s, c]]
}

fn mat_mul(a: Mat3, b: Mat3) -> Mat3 {
    let mut out = [[0.0f32; 3]; 3];
    for i in 0..3 {
        for j in 0..3 {
            out[i][j] = a[i][0] * b[0][j] + a[i][1] * b[1][j] + a[i][2] * b[2][j];
        }
    }
    out
}

fn mat_mul_point(m: Mat3, p: (f32, f32, f32)) -> (f32, f32, f32) {
    (
        m[0][0] * p.0 + m[0][1] * p.1 + m[0][2] * p.2,
        m[1][0] * p.0 + m[1][1] * p.1 + m[1][2] * p.2,
        m[2][0] * p.0 + m[2][1] * p.1 + m[2][2] * p.2,
    )
}

/// VA 0076ef30: フリーカメラの更新。入力軸でヨー・ピッチを進め（縦軸は大域で反転）、
/// 回転行列を作り、キー入力で移動ベクトルを組み立て、経過時間で拡縮して回転・速度を掛け、
/// 位置へ加える。シーンノードへ位置と回転を書き更新し、世界グリッドがあれば伝える。
#[allow(clippy::too_many_arguments)]
pub fn update_free_camera(
    state: &mut FreeCameraState,
    invert_y: bool,
    axis_scale: f32,
    base_move: (f32, f32, f32),
    speed_scale: f32,
    mut axis: impl FnMut(i32) -> i32,
    mut key_down: impl FnMut(i32, i32) -> bool,
    mut tick_count: impl FnMut() -> u32,
    mut set_node_transform: impl FnMut((f32, f32, f32), Mat3),
    mut update_node: impl FnMut(),
    mut get_world: impl FnMut() -> Option<usize>,
    mut get_grid: impl FnMut(usize) -> Option<usize>,
    mut grid_update: impl FnMut(usize, (f32, f32, f32), i32),
    mut grid_apply: impl FnMut(usize, (f32, f32, f32)),
) {
    let dx = axis(1);
    let mut dy = axis(2);
    if invert_y {
        dy = -dy;
    }
    state.yaw += dx as f32 * axis_scale;
    state.pitch += dy as f32 * axis_scale;
    let yaw_mat = z_rotation(state.yaw);
    let pitch_mat = x_rotation(state.pitch);
    let rot = mat_mul(yaw_mat, pitch_mat);
    let mut mv = base_move;
    if key_down(0, 0) {
        mv.1 += 10.0;
    }
    if key_down(1, 0) {
        mv.1 -= 10.0;
    }
    if key_down(3, 0) {
        mv.0 += 10.0;
    }
    if key_down(2, 0) {
        mv.0 -= 10.0;
    }
    if key_down(9, 0) {
        mv = (mv.0 * 2.0, mv.1 * 2.0, mv.2 * 2.0);
    }
    let now = tick_count();
    let mut dt: f32 = 0.0;
    if state.last_tick != 0 {
        dt = (now.wrapping_sub(state.last_tick)) as f32 / 1000.0;
        if !(dt < 1.0) {
            dt = 1.0;
        }
    }
    state.last_tick = now;
    let step = dt * 10.0;
    mv = (mv.0 * step, mv.1 * step, mv.2 * step);
    mv = mat_mul_point(rot, mv);
    mv = (mv.0 * speed_scale, mv.1 * speed_scale, mv.2 * speed_scale);
    state.pos = (state.pos.0 + mv.0, state.pos.1 + mv.1, state.pos.2 + mv.2);
    set_node_transform(state.pos, rot);
    update_node();
    if get_world().is_some() {
        if let Some(w) = get_world() {
            if get_grid(w).is_some() {
                let w2 = get_world().unwrap();
                let g = get_grid(w2).unwrap();
                grid_update(g, state.pos, 15);
                let w3 = get_world().unwrap();
                let g2 = get_grid(w3).unwrap();
                grid_apply(g2, state.pos);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn state_byte() {
        assert_eq!(check_state_byte([0, 1, 0, 0], || Some(0x26)), 1);
        assert_eq!(check_state_byte([0, 0, 0, 0], || Some(0x26)), 0);
        assert_eq!(check_state_byte([1, 0, 0, 0], || Some(0x25)), 0);
    }

    #[test]
    fn purge_list() {
        let mut items = vec![1usize, 2, 3];
        let log = RefCell::new(Vec::new());
        purge_global_list(&mut items,
            |i| if i == 2 { None } else { Some(i * 10) },
            |v| v == 10,
            |v| log.borrow_mut().push(v),
            |v, _, _, _| log.borrow_mut().push(v + 1));
        assert_eq!(items, vec![1]);
        assert_eq!(*log.borrow(), vec![30, 31]);
    }

    #[test]
    fn camera_moves_forward() {
        let mut st = FreeCameraState { last_tick: 1000, ..Default::default() };
        update_free_camera(&mut st, false, 0.01, (0.0, 0.0, 0.0), 1.0,
            |_| 0,
            |c, _| c == 0,
            || 1500,
            |_, _| {}, || {},
            || None, |_| None, |_, _, _| {}, |_, _| {});
        // dt=0.5 -> step 5; move.y=10*5=50, rotated identity -> pos.y=50
        assert_eq!(st.pos, (0.0, 50.0, 0.0));
        assert_eq!(st.last_tick, 1500);
    }
}
