//! B014 下書き: イメージスペース水変位エフェクトの初期化・描画・更新手順。
//!
//! 手順の順序と分岐は台帳トレースどおりに写し、テクスチャやノードへの
//! 実際の作用は名前つきシーム（トレイト）にする。

/// パラメータ生成・登録のシーム。
pub trait ImageSpaceSeam {
    /// テクスチャ配列サイズを設定する。
    fn set_texture_array_size(&mut self, size: i32);
    /// 内部配列のリサイズ。
    fn resize_inner(&mut self, size: i32);
    /// パラメータを新規生成し、その ID を返す。
    fn create_param(&mut self) -> usize;
    /// パラメータの初期化 (a, b)。
    fn init_param(&mut self, param: usize, a: i32, b: i32);
    /// パラメータのフィールド 0x55 へ 0 を書く。
    fn clear_param_field55(&mut self, param: usize);
    /// パラメータの追加初期化。
    fn extra_param_init(&mut self, param: usize);
    /// パラメータデータの複写 (slot, block, len)。
    fn copy_param_data(&mut self, param: usize, slot: i32, len: i32);
    /// パラメータ配列へ設定する。
    fn set_param_at(&mut self, index: i32, param: Option<usize>);
    /// エフェクトパラメータの設定 (index, a, b)。
    fn set_effect_param_at(&mut self, index: i32, a: i32, b: i32);
    /// 配列エントリの設定 (index, a, b, c, d)。
    fn set_array_entry(&mut self, index: i32, a: i32, b: i32, c: i32, d: i32);
    /// テクスチャとパラメータの登録 (index, texture, param, mode)。
    fn register(&mut self, index: i32, texture: usize, param: Option<usize>, mode: i32);
}

/// 設定からの初期化: 配列サイズ 9、内部リサイズ 2 の後、9 スロットぶん
/// パラメータを生成して (2, 6) で初期化し、フィールドを 0 にし、
/// スロット 0・1・6・7・8 のみ追加初期化を行い、設定値とともに登録する。
pub fn image_space_init_from_config<S: ImageSpaceSeam>(seam: &mut S, config_values: &[i32; 9]) {
    seam.set_texture_array_size(9);
    seam.resize_inner(2);
    for i in 0..9i32 {
        let param = seam.create_param();
        seam.init_param(param, 2, 6);
        seam.clear_param_field55(param);
        if matches!(i, 0 | 1 | 6 | 7 | 8) {
            seam.extra_param_init(param);
        }
        seam.set_param_at(i, Some(param));
        let value = config_values[i as usize];
        seam.register(i, value as usize, Some(param), 0);
    }
}

/// 初期化データからの初期化: 配列サイズ 11。
///
/// スロット 0 はパラメータ付き（データ複写あり）でモード 2 登録、
/// スロット 1..7 はパラメータ無しでモード 2 登録、
/// スロット 8・9 はパラメータ付き（複写あり）でモード 0 登録、
/// スロット 10 はパラメータ付き（複写なし）でモード 0 登録。
pub fn image_space_init_from_data<S: ImageSpaceSeam>(
    seam: &mut S,
    texture_main: usize,
    texture_alt: usize,
    textures_mid: &[usize; 7],
) {
    seam.set_texture_array_size(11);
    let param = seam.create_param();
    seam.init_param(param, 0, 0x18);
    seam.clear_param_field55(param);
    seam.copy_param_data(param, 3, 0x40);
    seam.register(0, texture_main, Some(param), 2);
    seam.set_param_at(0, Some(param));
    seam.set_effect_param_at(0, 1, 1);
    for i in 1..8i32 {
        seam.set_param_at(i, None);
        seam.set_array_entry(i, 2, 3, 0, 0);
        let texture = textures_mid[(i - 1) as usize];
        seam.register(i, texture, None, 2);
    }
    for slot in [8i32, 9] {
        let param = seam.create_param();
        seam.init_param(param, 0, 0x18);
        seam.copy_param_data(param, 3, 0x40);
        seam.register(slot, texture_main, Some(param), 0);
        seam.set_param_at(slot, Some(param));
        seam.set_effect_param_at(slot, 2, 1);
    }
    let param = seam.create_param();
    seam.init_param(param, 0, 0x18);
    seam.register(10, texture_alt, Some(param), 0);
    seam.set_param_at(10, Some(param));
    seam.set_effect_param_at(10, 1, 0);
}

/// 描画所有者のシーム。
pub trait DrawOwnerSeam {
    /// 描画開始。
    fn begin(&mut self);
    /// 描画終了。
    fn end(&mut self);
    /// エフェクトパラメータ設定。
    fn set_effect_params(&mut self, index: i32);
    /// バインド。
    fn bind(&mut self);
    /// パーツ描画。
    fn draw_part(&mut self, index: i32);
    /// カウンタ操作 (a, b)。
    fn counter_op(&mut self, a: i32, b: i32);
    /// 2 カウンタ加算 (a, b, c)。
    fn add_to_two_counters(&mut self, a: i32, b: i32, c: i32);
    /// 大域カウンタを 1 減らす。
    fn decrement_counter(&mut self);
}

/// 描画本体: 切り上げで得た n を使い、8 パーツのうち先頭と n 番目だけを描く。
/// 値が 1.0 未満なら 10 番も描き、最終パーツは 9 番（カウンタ操作つき）、
/// そうでなければ 8 番。最後に最終パーツを描き、値が 1.0 未満なら
/// カウンタを戻す。
#[allow(clippy::too_many_arguments)]
pub fn draw_owner_draw<S: DrawOwnerSeam>(
    seam: &mut S,
    value: f32,
    bounds_changed: bool,
    flag_cc: bool,
    flag_f94a9: bool,
) {
    seam.begin();
    let t = value.ceil();
    let mut n = t as i32;
    if bounds_changed && flag_cc && flag_f94a9 && n < 2 {
        n = 2;
    }
    for i in 0..8i32 {
        if i < 1 || i == n {
            seam.set_effect_params(i);
            seam.bind();
            seam.draw_part(i);
        }
    }
    let final_index;
    if value < 1.0 {
        seam.set_effect_params(10);
        seam.bind();
        seam.draw_part(10);
        if value < 1.0 {
            final_index = 9;
            seam.counter_op(1, 1);
            seam.add_to_two_counters(6, 7, 0);
        } else {
            final_index = 8;
        }
    } else {
        final_index = 8;
    }
    seam.set_effect_params(final_index);
    seam.bind();
    seam.draw_part(final_index);
    if value < 1.0 {
        seam.decrement_counter();
        seam.counter_op(0, 0);
    }
    seam.end();
}

/// 水変位の更新状態。
#[derive(Debug, Default, Clone, PartialEq)]
pub struct WaterUpdateState {
    /// 現在時刻。
    pub time: f32,
    /// 累積。
    pub accumulated: f32,
    /// 前回時刻。
    pub previous: f32,
    /// 初回フラグ 0x2c。
    pub flag_first: bool,
    /// 有効フラグ 0x2d。
    pub flag_active: bool,
    /// カウンタ 0x3c。
    pub counter: i32,
    /// 実行印 0x40。
    pub ran: bool,
    /// 値 0x34。
    pub value34: f32,
    /// ベクトル 0x44。
    pub vec44: [f32; 4],
    /// ベクトル 0x54。
    pub vec54: [f32; 4],
    /// ベクトル 0x64 (xy のみ使用)。
    pub vec64: [f32; 2],
}

/// 水変位の更新シーム。
pub trait WaterUpdateSeam {
    /// テクスチャの初期化 (slot)。
    fn init_texture(&mut self, slot: i32);
    /// テクスチャ参照の付け替え (dst, src)。
    fn assign_texture(&mut self, dst: i32, src: i32);
    /// ノードのアキュムレータ設定 (node, slot, texture, flag)。
    fn set_accumulator(&mut self, node: i32, slot: i32, texture: i32, flag: i32);
    /// ノードの配信 (node, emitter)。
    fn dispatch(&mut self, node: i32, emitter: i32);
    /// エミッタのパラメータ設定 (emitter, slot, x, y, z, w)。
    fn set_emitter_param(&mut self, emitter: i32, slot: i32, x: f32, y: f32, z: f32, w: f32);
    /// ウィジェットの用意。
    fn ensure_widget(&mut self);
    /// ウィジェットでの配信 (node, emitter)。
    fn dispatch_with_widget(&mut self, node: i32, emitter: i32);
    /// 点列バッファの解放。
    fn free_point_buffers(&mut self);
    /// 表示マネージャ呼び出し (tex_a, tex_b)。
    fn present(&mut self, tex_a: i32, tex_b: i32);
    /// テクスチャの後始末。
    fn release_texture(&mut self, slot: i32);
    /// テクスチャに内容があるか。
    fn texture_has_content(&self, slot: i32) -> bool;
}

/// エミッタへ 5 スロットぶんの共通パラメータを設定する。
fn set_common_emitter_params<S: WaterUpdateSeam>(seam: &mut S, state: &WaterUpdateState, emitter: i32) {
    seam.set_emitter_param(emitter, 0, state.time, 0.0, 0.0, 0.0);
    seam.set_emitter_param(emitter, 1, state.value34, 0.0, 0.0, 0.0);
    seam.set_emitter_param(emitter, 2, state.vec64[0], state.vec64[1], 0.0, 0.0);
    seam.set_emitter_param(emitter, 4, state.vec44[0], state.vec44[1], state.vec44[2], state.vec44[3]);
    seam.set_emitter_param(emitter, 5, state.vec54[0], state.vec54[1], state.vec54[2], state.vec54[3]);
}

/// 水変位の更新本体（テクスチャ ID は論理スロット: 34/44/54/64 と資産 1）。
///
/// 時刻を進め（分岐は両側同一の式）、初回パス→有効パス（点列の接線計算を
/// 含む）→ステップ刻みの反復パス→偶数フレーム時の表示→後始末、の順。
#[allow(clippy::too_many_arguments)]
pub fn water_update_passes<S: WaterUpdateSeam>(
    seam: &mut S,
    state: &mut WaterUpdateState,
    step: f32,
    time_increment: f32,
    prev_points: &[[f32; 2]],
    cur_points: &[[f32; 2]],
) {
    let next_time = state.time + time_increment;
    state.time = next_time;
    state.accumulated += next_time;
    seam.init_texture(64);
    if state.flag_first {
        seam.set_accumulator(0, 0, 34, 0);
        seam.set_accumulator(0, 1, 1, 1);
        seam.dispatch(0, 0);
        seam.assign_texture(44, 1);
        seam.assign_texture(54, 34);
        seam.assign_texture(34, 44);
        state.flag_first = false;
    }
    if state.flag_active {
        set_common_emitter_params(seam, state, 1);
        seam.set_accumulator(1, 0, 34, 0);
        seam.set_accumulator(1, 1, 1, 0);
        seam.dispatch(1, 1);
        if state.flag_active {
            state.counter = 0;
            seam.set_accumulator(2, 0, 34, 0);
            if !cur_points.is_empty() {
                seam.ensure_widget();
                let mut vec6c = [0.0f32; 4];
                let mut vec7c = [0.0f32; 4];
                for i in 0..cur_points.len() {
                    let endpoint = cur_points[i];
                    vec6c[0] = prev_points[i][0] - endpoint[0];
                    vec7c[0] = prev_points[i][1] - endpoint[1];
                    vec6c[2] = endpoint[0];
                    let mut tangent = [-vec7c[0], vec6c[0]];
                    let len = (tangent[0] * tangent[0] + tangent[1] * tangent[1]).sqrt();
                    if len != 0.0 {
                        tangent[0] /= len;
                        tangent[1] /= len;
                    }
                    vec6c[1] = tangent[0];
                    vec7c[1] = tangent[1];
                    vec7c[2] = endpoint[1];
                    seam.set_emitter_param(2, 0, vec6c[0], vec6c[1], vec6c[2], vec6c[3]);
                    seam.set_emitter_param(2, 1, vec7c[0], vec7c[1], vec7c[2], vec7c[3]);
                    seam.dispatch_with_widget(2, 2);
                    state.counter += 1;
                }
                seam.free_point_buffers();
            }
        }
    }
    state.ran = false;
    seam.assign_texture(44, 1);
    seam.assign_texture(54, 34);
    seam.assign_texture(34, 44);
    let mut frames = 0i32;
    while state.time - state.previous > step {
        state.previous += step;
        if state.flag_active {
            frames += 1;
            set_common_emitter_params(seam, state, 4);
            seam.set_accumulator(4, 0, 34, 0);
            seam.set_accumulator(4, 1, 54, 1);
            seam.dispatch(4, 4);
            state.ran = true;
            seam.assign_texture(44, 54);
            seam.assign_texture(54, 34);
            seam.assign_texture(34, 44);
        }
    }
    if frames % 2 == 0 {
        seam.present(54, 34);
    }
    if seam.texture_has_content(64) {
        seam.release_texture(64);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Rec {
        log: Vec<String>,
    }
    impl ImageSpaceSeam for Rec {
        fn set_texture_array_size(&mut self, s: i32) { self.log.push(format!("size{s}")); }
        fn resize_inner(&mut self, s: i32) { self.log.push(format!("resize{s}")); }
        fn create_param(&mut self) -> usize { self.log.push("new".into()); self.log.len() }
        fn init_param(&mut self, _p: usize, a: i32, b: i32) { self.log.push(format!("init{a},{b}")); }
        fn clear_param_field55(&mut self, _p: usize) { self.log.push("clr".into()); }
        fn extra_param_init(&mut self, _p: usize) { self.log.push("extra".into()); }
        fn copy_param_data(&mut self, _p: usize, s: i32, l: i32) { self.log.push(format!("copy{s},{l}")); }
        fn set_param_at(&mut self, i: i32, _p: Option<usize>) { self.log.push(format!("set{i}")); }
        fn set_effect_param_at(&mut self, i: i32, a: i32, b: i32) { self.log.push(format!("eff{i},{a},{b}")); }
        fn set_array_entry(&mut self, i: i32, _a: i32, _b: i32, _c: i32, _d: i32) { self.log.push(format!("arr{i}")); }
        fn register(&mut self, i: i32, _t: usize, _p: Option<usize>, m: i32) { self.log.push(format!("reg{i},{m}")); }
    }

    #[test]
    fn init_from_config_order() {
        let mut rec = Rec::default();
        image_space_init_from_config(&mut rec, &[10, 11, 12, 13, 14, 15, 16, 17, 18]);
        assert_eq!(rec.log[0], "size9");
        assert_eq!(rec.log[1], "resize2");
        // スロット 0 は追加初期化あり、スロット 2 は無し
        let extras = rec.log.iter().filter(|l| l.as_str() == "extra").count();
        assert_eq!(extras, 5);
        assert!(rec.log.contains(&"reg8,0".to_string()));
    }

    #[test]
    fn init_from_data_slots() {
        let mut rec = Rec::default();
        image_space_init_from_data(&mut rec, 100, 200, &[1, 2, 3, 4, 5, 6, 7]);
        assert_eq!(rec.log[0], "size11");
        assert!(rec.log.contains(&"reg0,2".to_string()));
        assert!(rec.log.contains(&"reg10,0".to_string()));
        assert!(rec.log.contains(&"eff10,1,0".to_string()));
        // 複写は スロット 0・8・9 の 3 回
        let copies = rec.log.iter().filter(|l| l.starts_with("copy")).count();
        assert_eq!(copies, 3);
    }

    #[derive(Default)]
    struct DrawRec {
        drawn: Vec<i32>,
    }
    impl DrawOwnerSeam for DrawRec {
        fn begin(&mut self) {}
        fn end(&mut self) {}
        fn set_effect_params(&mut self, _i: i32) {}
        fn bind(&mut self) {}
        fn draw_part(&mut self, i: i32) { self.drawn.push(i); }
        fn counter_op(&mut self, _a: i32, _b: i32) {}
        fn add_to_two_counters(&mut self, _a: i32, _b: i32, _c: i32) {}
        fn decrement_counter(&mut self) {}
    }

    #[test]
    fn draw_selects_first_and_nth() {
        let mut rec = DrawRec::default();
        draw_owner_draw(&mut rec, 3.2, false, false, false);
        // ceil(3.2)=4 → パーツ 0 と 4、最終は 8
        assert_eq!(rec.drawn, vec![0, 4, 8]);
        let mut rec2 = DrawRec::default();
        draw_owner_draw(&mut rec2, 0.5, false, false, false);
        // n=1 → パーツ 0 と 1、次に 10、最終は 9
        assert_eq!(rec2.drawn, vec![0, 1, 10, 9]);
    }
}
