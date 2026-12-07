//! B014 下書き: ワールド状態リセット、大域位置更新、物理ボディ生成、
//! モデル状態切替。
//!
//! 状態代入の順序は台帳トレースどおり。生成や読み込みの本体は
//! 名前つきシームにし、組み立て計算はこちらに残す。

/// ワールド所有オブジェクトの状態（リセット対象フィールド群）。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct WorldState {
    /// 値 0x70。
    pub value70: i32,
    /// 値 0xd0。
    pub value_d0: i32,
    /// フラグ 0x4c。
    pub flags4c: i32,
    /// 親フラグ 0x4e。
    pub parent_flags4e: i32,
    /// 値 0x7c。
    pub value7c: f32,
    /// 値 0x40。
    pub value40: i32,
    /// 値 0x44。
    pub value44: i32,
    /// 値 0x90。
    pub value90: f32,
    /// 値 0x74。
    pub value74: i32,
    /// 値 0x78。
    pub value78: i32,
    /// 値 0x94。
    pub value94: f32,
    /// 値 0x98。
    pub value98: f32,
    /// 値 0xc8。
    pub value_c8: f32,
    /// 値 0x9c。
    pub value9c: i32,
    /// 値 0x48。
    pub value48: i32,
    /// 値 0xcc。
    pub value_cc: f32,
}

/// ワールドリセットのシーム。
pub trait WorldResetSeam {
    /// 既定チェック（真なら追加リセットをしない）。
    fn already_initialized(&mut self) -> bool;
    /// サブリセット呼び出し。
    fn sub_reset(&mut self);
    /// 参照のクリア。
    fn clear_reference(&mut self);
    /// マップ 1 のクリア。
    fn clear_map_a(&mut self);
    /// マップ 2 のクリア。
    fn clear_map_b(&mut self);
    /// 大域既定値（値 0xc8 へ入るもの）。
    fn global_default(&self) -> f32;
}

/// ワールド状態のリセット本体。
///
/// 先に 4 フィールドを 0 にする。既定チェックが偽のときフラグへ 1 を立てる
/// （条件が付くのはこの 1 文だけ）。以後は無条件で、各値を順に初期化し、
/// サブリセットと 3 つのクリアを行う。
pub fn reset_world_state<S: WorldResetSeam>(state: &mut WorldState, seam: &mut S) {
    state.value70 = 0;
    state.value_d0 = 0;
    state.flags4c = 0;
    state.parent_flags4e = 0;
    if !seam.already_initialized() {
        state.flags4c |= 1;
    }
    state.value7c = 0.0;
    state.value40 = 0;
    state.value44 = 0;
    state.value90 = 1.0;
    state.value74 = 0;
    state.value78 = 0;
    state.value94 = 0.0;
    state.value98 = 0.0;
    seam.sub_reset();
    state.value_c8 = seam.global_default();
    state.value9c = 0;
    state.value48 = 0;
    state.value_cc = 0.0;
    seam.clear_reference();
    seam.clear_map_a();
    seam.clear_map_b();
}

/// 大域位置まわりの状態。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct GlobalPositionState {
    /// 現在位置。
    pub position: [f32; 3],
    /// フラグ（0 に戻される）。
    pub flag: i32,
    /// キャッシュ済みワールド ID。
    pub cached_world: usize,
    /// 上限で丸められる値。
    pub value: f32,
}

/// 大域位置更新: 位置を取り込み、フラグを 0 にし、ワールドを引き直し、
/// 値が 2048.0 を超えていれば 2048.0 に丸める。
pub fn update_global_position(
    state: &mut GlobalPositionState,
    lookup_world: &mut dyn FnMut(&[f32; 3]) -> usize,
) {
    let position = state.position;
    state.flag = 0;
    state.cached_world = lookup_world(&position);
    if state.value > 2048.0 {
        state.value = 2048.0;
    }
}

/// 物理ボディ生成の入力組み立て結果。
#[derive(Debug, Clone, PartialEq)]
pub struct BodyInfo {
    /// 形状 ID（生成シームの戻り）。
    pub shape: usize,
    /// 運動種別（常に 7）。
    pub motion: i32,
    /// フィルタ（常に 0x50015）。
    pub filter: u32,
    /// 位置（スケーリング済み）。
    pub position: [f32; 3],
    /// 回転（クォータニオン）。
    pub rotation: [f32; 4],
}

/// スケーリングに使う倍精度定数（ビットパターンで厳密に指定）。
pub const BOUND_SCALE: f64 = f64::from_bits(0x3fc2_49c8_e000_0000);

/// 箱形状の第 2 引数に渡す単精度定数（ビットパターンで厳密に指定）。
pub const BOX_RADIUS: f32 = f32::from_bits(0x3d4c_cccd);

/// 物理ボディ生成のシーム。
pub trait BodyCreateSeam {
    /// 境界を取得する（広がりを返す）。セル判定より先に呼ばれる。
    fn retrieve_bound(&mut self) -> [f32; 3];
    /// セルがあるか。
    fn has_cell(&self) -> bool;
    /// セルのフラグ。
    fn cell_flags(&self) -> u32;
    /// セル経由のワールド。
    fn cell_world(&mut self) -> usize;
    /// 前処理 1: 単位値での準備呼び出し。
    fn prepare_unit(&mut self, value: f32);
    /// 前処理 2: シーンのスケールを設定する。
    fn set_scene_scale(&mut self, scale: f32);
    /// 前処理 3: シーンの更新呼び出し。
    fn update_scene(&mut self);
    /// 前処理 4: 変換の算出呼び出し（結果は使わない）。
    fn compute_transform(&mut self);
    /// 位置の取得。
    fn position(&self) -> [f32; 3];
    /// 回転クォータニオンの構築。
    fn build_rotation(&mut self) -> [f32; 4];
    /// 箱形状の生成（半分サイズと第 2 引数で）。
    fn create_box(&mut self, half: [f32; 3], radius: f32) -> usize;
    /// 補助オブジェクトの生成。
    fn create_aux(&mut self) -> usize;
    /// 箱と補助から形状を包む。
    fn wrap_shape(&mut self, box_id: usize, aux_id: usize) -> usize;
    /// ボディの構築。
    fn construct_body(&mut self, info: &BodyInfo) -> usize;
    /// 衝突オブジェクトの構築。
    fn construct_collision(&mut self) -> usize;
    /// 追加オブジェクトの構築。
    fn construct_extra(&mut self) -> usize;
    /// 追加オブジェクトへフラグ 2 を立てる。
    fn set_extra_flag2(&mut self, extra: usize);
    /// 追加オブジェクトをシーンへ付ける。
    fn attach_extra_to_scene(&mut self, extra: usize);
    /// 衝突オブジェクトへボディを付ける。
    fn attach_collision_to_body(&mut self, collision: usize, body: usize);
    /// ボディのシーン呼び出し（第 2 引数は 0）。
    fn body_scene_call(&mut self, body: usize, arg: i32);
    /// ボディをワールドへ追加する。
    fn add_world(&mut self, body: usize, world: usize);
}

/// 物理ボディ生成の本体手順。
///
/// 先に境界を取得し、セルが無ければ戻る。ワールドはセルフラグ bit0 で
/// 分岐（セル経由か大域キャッシュか）。前処理の呼び出し列を順に行い、
/// 半分サイズと位置は倍精度定数でスケーリングしてから単精度へ落とす。
/// フィルタ 0x50015、運動 7 で組み立て、末尾の生成列を順に行う。
/// 箱の第 2 引数には単精度定数 BOX_RADIUS を渡す。
pub fn create_physics_body<S: BodyCreateSeam>(
    seam: &mut S,
    global_world: usize,
) -> Option<BodyInfo> {
    let extent = seam.retrieve_bound();
    if !seam.has_cell() {
        return None;
    }
    let world = if seam.cell_flags() & 1 != 0 {
        seam.cell_world()
    } else {
        global_world
    };
    if world == 0 {
        return None;
    }
    seam.prepare_unit(1.0);
    seam.set_scene_scale(1.0f32.abs());
    seam.update_scene();
    seam.compute_transform();
    let _ = seam.position();
    let half = [
        (extent[0] as f64 * BOUND_SCALE) as f32,
        (extent[1] as f64 * BOUND_SCALE) as f32,
        (extent[2] as f64 * BOUND_SCALE) as f32,
    ];
    let box_id = seam.create_box(half, BOX_RADIUS);
    let aux_id = seam.create_aux();
    let shape = seam.wrap_shape(box_id, aux_id);
    let rotation = seam.build_rotation();
    let pos = seam.position();
    let position = [
        (pos[0] as f64 * BOUND_SCALE) as f32,
        (pos[1] as f64 * BOUND_SCALE) as f32,
        (pos[2] as f64 * BOUND_SCALE) as f32,
    ];
    let info = BodyInfo {
        shape,
        motion: 7,
        filter: 0x50015,
        position,
        rotation,
    };
    let body = seam.construct_body(&info);
    let collision = seam.construct_collision();
    let extra = seam.construct_extra();
    seam.set_extra_flag2(extra);
    seam.attach_extra_to_scene(extra);
    seam.attach_collision_to_body(collision, body);
    seam.body_scene_call(body, 0);
    if body != 0 {
        seam.add_world(body, world);
    }
    Some(info)
}

/// モデル状態切替の大域群。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct ModelGlobals {
    /// 有効フラグ 0x1970。
    pub enabled: bool,
    /// ブレンド値 0x197c。
    pub blend_value: f32,
    /// 値 0x1974。
    pub value1974: f32,
    /// 値 0x1978。
    pub value1978: f32,
    /// 位置 0x19cc。
    pub position_cc: [f32; 3],
    /// 位置 0x19a0。
    pub position_a0: [f32; 3],
    /// 通知済みフラグ 0x1971。
    pub notified: bool,
    /// 入力値の記録。
    pub input: i32,
    /// 有効印 0xba89。
    pub active: bool,
}

/// モデル状態切替のシーム。
pub trait ModelStateSeam {
    /// 状態オブジェクトのビット (2, 3, 4) のいずれかが立っているか。
    fn state_has_any_bit(&mut self) -> Option<bool>;
    /// イベント送信（種別コード付き）。
    fn fire_event(&mut self, which: i32);
    /// 付随呼び出し。
    fn secondary_call(&mut self);
}

/// モデル状態切替の本体（元の switch 以後）。
///
/// 入力値を記録し有効印を立ててから switch: 種別 0 は有効化しブレンドへ
/// 既定値、種別 1 は無効化、種別 2 はモード 3 なら有効化しブレンド
/// （正でなければ既定値）。switch の後は種別によらず、各値のリセット、
/// 状態イベントの出し分け、最終呼び出しを無条件に行う。状態イベントは
/// 「状態があり未通知」が偽の場合にも第 2 枝（通知済みかつモード 2 以外）
/// が発火しうる。
pub fn apply_model_state_switch<S: ModelStateSeam>(
    seam: &mut S,
    globals: &mut ModelGlobals,
    arg: i32,
    kind: i32,
    mode: i32,
    blend: f32,
    default_blend: f32,
    sentinel_position: [f32; 3],
) {
    globals.input = arg;
    globals.active = true;
    match kind {
        0 => {
            globals.enabled = true;
            globals.blend_value = default_blend;
        }
        1 => {
            globals.enabled = false;
        }
        2 => {
            if mode == 3 {
                globals.enabled = true;
                globals.blend_value = if blend > 0.0 { blend } else { default_blend };
            }
        }
        _ => {}
    }
    globals.value1974 = 0.0;
    globals.value1978 = 0.0;
    globals.position_cc = sentinel_position;
    globals.position_a0 = sentinel_position;
    let state = seam.state_has_any_bit();
    if state.is_some() && !globals.notified {
        if state.unwrap() && mode == 2 {
            globals.notified = true;
            seam.fire_event(0);
        }
    } else if globals.notified && mode != 2 {
        globals.notified = false;
        seam.fire_event(1);
    }
    seam.secondary_call();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn world_reset_paths() {
        struct Seam;
        impl WorldResetSeam for Seam {
            fn already_initialized(&mut self) -> bool { false }
            fn sub_reset(&mut self) {}
            fn clear_reference(&mut self) {}
            fn clear_map_a(&mut self) {}
            fn clear_map_b(&mut self) {}
            fn global_default(&self) -> f32 { 123.0 }
        }
        let mut state = WorldState { value70: 9, ..Default::default() };
        reset_world_state(&mut state, &mut Seam);
        assert_eq!(state.value70, 0);
        assert_eq!(state.flags4c, 1);
        assert_eq!(state.value90, 1.0);
        assert_eq!(state.value_c8, 123.0);
    }

    #[test]
    fn world_reset_initialized_still_resets_rest() {
        // チェックが真でもフラグの 1 立て以外は無条件に実行される。
        struct Seam;
        impl WorldResetSeam for Seam {
            fn already_initialized(&mut self) -> bool { true }
            fn sub_reset(&mut self) {}
            fn clear_reference(&mut self) {}
            fn clear_map_a(&mut self) {}
            fn clear_map_b(&mut self) {}
            fn global_default(&self) -> f32 { 7.0 }
        }
        let mut state = WorldState { value90: 9.0, value_c8: 9.0, ..Default::default() };
        reset_world_state(&mut state, &mut Seam);
        assert_eq!(state.flags4c, 0);
        assert_eq!(state.value90, 1.0);
        assert_eq!(state.value_c8, 7.0);
    }

    #[test]
    fn global_position_clamps() {
        let mut state = GlobalPositionState {
            position: [1.0, 2.0, 3.0],
            flag: 5,
            cached_world: 0,
            value: 3000.0,
        };
        update_global_position(&mut state, &mut |_| 42);
        assert_eq!(state.flag, 0);
        assert_eq!(state.cached_world, 42);
        assert_eq!(state.value, 2048.0);
    }

    #[test]
    fn model_switch_case2_mode3() {
        struct Seam;
        impl ModelStateSeam for Seam {
            fn state_has_any_bit(&mut self) -> Option<bool> { Some(true) }
            fn fire_event(&mut self, _w: i32) {}
            fn secondary_call(&mut self) {}
        }
        let mut g = ModelGlobals::default();
        apply_model_state_switch(&mut Seam, &mut g, 5, 2, 3, 0.0, 0.75, [0.0; 3]);
        assert!(g.enabled);
        assert_eq!(g.blend_value, 0.75);
        assert_eq!(g.input, 5);
        assert!(g.active);
        apply_model_state_switch(&mut Seam, &mut g, 5, 2, 3, 2.0, 0.75, [0.0; 3]);
        assert_eq!(g.blend_value, 2.0);
        apply_model_state_switch(&mut Seam, &mut g, 5, 1, 0, 0.0, 0.75, [0.0; 3]);
        assert!(!g.enabled);
    }

    #[test]
    fn model_switch_tail_runs_for_all_kinds() {
        // 種別 2・モード 3 でも switch 後にリセットと最終呼び出しが続く。
        #[derive(Default)]
        struct Seam { secondary: i32, events: Vec<i32> }
        impl ModelStateSeam for Seam {
            fn state_has_any_bit(&mut self) -> Option<bool> { None }
            fn fire_event(&mut self, w: i32) { self.events.push(w); }
            fn secondary_call(&mut self) { self.secondary += 1; }
        }
        let mut seam = Seam::default();
        let mut g = ModelGlobals { value1974: 9.0, notified: true, ..Default::default() };
        apply_model_state_switch(&mut seam, &mut g, 0, 2, 3, 1.0, 0.75, [4.0; 3]);
        assert_eq!(g.value1974, 0.0);
        assert_eq!(g.position_cc, [4.0; 3]);
        assert_eq!(seam.secondary, 1);
        // 状態が無くても、通知済みかつモード 2 以外なら第 2 枝が発火する。
        assert_eq!(seam.events, vec![1]);
        assert!(!g.notified);
    }
}
