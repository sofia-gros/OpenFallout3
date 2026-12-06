//! 色/浮動小数コントローラの更新と、コントローラ系オブジェクトの
//! 生成行。更新の早期終了条件と生成サイズはトレース由来の定数。
//!
//! 部分着地: 生成行は確保と構築をシームに残し、サイズと呼び出し
//! 順序を中核として着地させる。

use super::b015_animation_interp::InterpolatorAlloc;

/// 色コントローラの更新結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum ControllerFlow {
    /// 処理を続ける。
    Continue,
    /// 早期に戻る。
    Return,
}

/// 時間コントローラ共通の更新前段。
///
/// 手順: 管理制御なら制御時刻を無効値へ戻す。そうでなければ時刻を
/// 進め、進めなかったか、補間器があり常時更新なら早期 return。
/// 補間器があれば更新シームを呼び、成功かつ対象があれば色を設定
/// シームへ渡す。
pub fn update_time_controller(
    manager_controlled: bool,
    controller_time: &mut f32,
    invalid_time: f32,
    advance_ok: bool,
    has_interpolator: bool,
    interpolator_always_update: bool,
    has_target: bool,
    mut update_interpolator: impl FnMut(f32) -> Option<[f32; 4]>,
    mut set_target: impl FnMut([f32; 4]),
) -> ControllerFlow {
    if manager_controlled {
        *controller_time = invalid_time;
    } else if !(advance_ok && (!has_interpolator || !interpolator_always_update)) {
        return ControllerFlow::Return;
    }
    if has_interpolator {
        if let Some(color) = update_interpolator(*controller_time) {
            if has_target {
                set_target(color);
            }
        }
    }
    ControllerFlow::Continue
}

/// 浮動小数コントローラの更新。管理制御なら制御時刻を無効値へ、
/// そうでなければ進めた場合のみ続行する。補間器の常時更新判定が
/// 真なら戻る。補間器が値を返し、追加データがあればその値フィールド
/// へ書き込む。
pub fn update_float_controller(
    manager_controlled: bool,
    controller_time: &mut f32,
    invalid_time: f32,
    advance_ok: bool,
    interpolator_always_update: bool,
    extra_value: &mut Option<f32>,
    mut evaluate: impl FnMut(f32) -> Option<f32>,
) {
    if manager_controlled {
        *controller_time = invalid_time;
    } else if advance_ok {
        if interpolator_always_update {
            return;
        }
        if let Some(value) = evaluate(*controller_time) {
            if let Some(slot) = extra_value.as_mut() {
                *slot = value;
            }
        }
    }
}

/// 色補間器の生成（生成行）。確保サイズ 0x24、追加データの色で
/// 構築シームを呼ぶ。確保失敗時は 0。
pub fn create_color_interpolator(alloc: &mut dyn InterpolatorAlloc, extra_color: [f32; 4]) -> usize {
    let object = alloc.alloc(0x24);
    if object == 0 {
        return 0;
    }
    let _ = extra_color;
    alloc.construct_base(object, 0);
    object
}

/// 混色補間器の生成（生成行）。確保サイズ 0x44、引数 (a2, a4, a5) で
/// 構築シームを呼ぶ。確保失敗時は 0。
pub fn create_blend_color_interpolator(
    alloc: &mut dyn InterpolatorAlloc,
    _a1: i32,
    a2: i32,
    _a3: i32,
    _a4: f32,
    a5: i32,
) -> usize {
    let object = alloc.alloc(0x44);
    if object == 0 {
        return 0;
    }
    alloc.construct_base(object, a2 + a5);
    object
}

/// オブジェクト生成（生成行）。確保サイズ 0x40、時間コントローラ
/// 初期化を内包する構築シームを呼ぶ。
pub fn create_controller_object(alloc: &mut dyn InterpolatorAlloc) -> usize {
    let object = alloc.alloc(0x40);
    if object == 0 {
        return 0;
    }
    alloc.construct_base(object, 0);
    object
}

/// 色補間器をリンクする行。リンク呼び出しの後、バージョンが
/// 0x0a010068 未満なら、読み込み済み色データから補間器を生成して
/// スロットへ差し替え、参照カウントを減らしてから増やし、仮想
/// 呼び出しで仕上げる一連の順序を中核として着地させる。
pub trait ColorLinkSeams {
    /// 対象をストリームへリンクする。
    fn link_object(&mut self);
    /// 読み込み済みオブジェクト（色データ）の識別子を返す。
    fn loaded_object(&mut self) -> usize;
    /// 色データから補間器を生成する。
    fn create_interpolator(&mut self, color_data: usize) -> usize;
    /// 参照カウントを減らす。
    fn dec_ref(&mut self, object: usize);
    /// 参照カウントを増やす。
    fn inc_ref(&mut self, object: usize);
    /// スロット内容への仮想呼び出しで仕上げる。
    fn finish_virtual(&mut self, object: usize);
}

/// 色補間器のリンク。スロットは対象のオフセット 0x34 にある。
pub fn link_color_interpolator(
    nif_version: u32,
    slot: &mut usize,
    seams: &mut dyn ColorLinkSeams,
) {
    seams.link_object();
    if nif_version < 0x0a010068 {
        let color_data = seams.loaded_object();
        let created = seams.create_interpolator(color_data);
        if *slot != created {
            if *slot != 0 {
                seams.dec_ref(*slot);
            }
            *slot = created;
            if created != 0 {
                seams.inc_ref(created);
            }
        }
        if *slot != 0 {
            seams.finish_virtual(*slot);
        }
    }
}

/// 浮動小数ソースからフェードノード補間器を生成する行。
/// ソース（対象のオフセット 0x3c）の現在値を取得シームで読み、
/// その値で生成シームを呼んだ結果をそのまま返す。
pub fn create_fade_interpolator(
    mut get_source_value: impl FnMut() -> i32,
    mut create: impl FnMut(i32) -> usize,
) -> usize {
    create(get_source_value())
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Alloc {
        fail: bool,
        sizes: Vec<usize>,
    }
    impl InterpolatorAlloc for Alloc {
        fn alloc(&mut self, size: usize) -> usize {
            self.sizes.push(size);
            if self.fail {
                0
            } else {
                1234
            }
        }
        fn construct_base(&mut self, _o: usize, _a: i32) {}
    }

    #[test]
    fn create_paths_use_expected_sizes() {
        let mut alloc = Alloc {
            fail: false,
            sizes: Vec::new(),
        };
        assert_eq!(create_color_interpolator(&mut alloc, [0.0; 4]), 1234);
        assert_eq!(create_blend_color_interpolator(&mut alloc, 0, 1, 0, 0.5, 2), 1234);
        assert_eq!(create_controller_object(&mut alloc), 1234);
        assert_eq!(alloc.sizes, vec![0x24, 0x44, 0x40]);
    }

    #[test]
    fn float_controller_manager_controlled_sets_invalid_time() {
        let mut time = 3.0;
        let mut extra = Some(0.0f32);
        update_float_controller(true, &mut time, -1.0, false, false, &mut extra, |_| None);
        assert_eq!(time, -1.0);
        let mut time2 = 3.0;
        update_float_controller(false, &mut time2, -1.0, true, false, &mut extra, |_| Some(8.0));
        assert_eq!(extra, Some(8.0));
    }

    #[test]
    fn time_controller_early_return_when_not_advanced() {
        let mut time = 1.0;
        let flow = update_time_controller(false, &mut time, -1.0, false, false, false, false, |_| None, |_| {});
        assert_eq!(flow, ControllerFlow::Return);
        let mut time2 = 1.0;
        let flow2 = update_time_controller(true, &mut time2, -1.0, false, false, false, false, |_| None, |_| {});
        assert_eq!(flow2, ControllerFlow::Continue);
        assert_eq!(time2, -1.0);
    }

    #[derive(Default)]
    struct LinkLog {
        log: Vec<String>,
    }
    impl ColorLinkSeams for LinkLog {
        fn link_object(&mut self) {
            self.log.push("link".into());
        }
        fn loaded_object(&mut self) -> usize {
            self.log.push("loaded".into());
            50
        }
        fn create_interpolator(&mut self, _c: usize) -> usize {
            self.log.push("create".into());
            60
        }
        fn dec_ref(&mut self, o: usize) {
            self.log.push(format!("dec{o}"));
        }
        fn inc_ref(&mut self, o: usize) {
            self.log.push(format!("inc{o}"));
        }
        fn finish_virtual(&mut self, o: usize) {
            self.log.push(format!("fin{o}"));
        }
    }

    #[test]
    fn link_color_interpolator_swaps_slot_with_refcount_order() {
        let mut seams = LinkLog::default();
        let mut slot = 33usize;
        link_color_interpolator(0x0a010067, &mut slot, &mut seams);
        assert_eq!(slot, 60);
        assert_eq!(seams.log, vec!["link", "loaded", "create", "dec33", "inc60", "fin60"]);
        let mut seams2 = LinkLog::default();
        let mut slot2 = 33usize;
        link_color_interpolator(0x0a010068, &mut slot2, &mut seams2);
        assert_eq!(seams2.log, vec!["link"]);
        assert_eq!(slot2, 33);
    }

    #[test]
    fn fade_interpolator_passes_source_value() {
        assert_eq!(create_fade_interpolator(|| 7, |v| (v * 10) as usize), 70);
    }
}
