//! 単一補間器コントローラの下書き。
//!
//! 補間器を 1 つだけ保持する時間コントローラの本体群。補間器の
//! 差し替えは参照カウントの増減を伴い、管理側制御のときは
//! キー時刻の更新を早期に打ち切る。

/// 参照カウント付きオブジェクトのモデル。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefCounted {
    /// 参照カウント。
    pub ref_count: i32,
    /// 削除済みかどうか。
    pub deleted: bool,
}

impl RefCounted {
    /// 参照を 1 つ減らし、0 になったら削除済みにする。削除に
    /// 至った場合に true を返す。
    pub fn dec_ref(&mut self) -> bool {
        self.ref_count -= 1;
        if self.ref_count == 0 {
            self.deleted = true;
            return true;
        }
        false
    }
    /// 参照を 1 つ増やす。
    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
    }
}

/// 単一補間器コントローラの状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SingleInterpControllerState {
    /// フラグ語（破棄時にビット 0x20 が落とされる）。
    pub flags: u16,
    /// 保持する補間器。
    pub interpolator: Option<RefCounted>,
    /// 管理側制御かどうか。
    pub manager_controlled: bool,
    /// キー時刻の下限。
    pub lo_key_time: f32,
    /// キー時刻の上限。
    pub hi_key_time: f32,
    /// 対象ホルダの照合値。
    pub holder_key: i32,
}

/// 破棄本体。基底破棄フックを呼び、フラグ語のビット 0x20 を
/// 落とす。
pub fn destroy_single_interp_controller(
    state: &mut SingleInterpControllerState,
    base_destroy: &mut dyn FnMut(),
) {
    base_destroy();
    state.flags &= 0xffdf;
}

/// 対象への仮想呼び出し本体。保持する対象ポインタを引数に、
/// 関数表スロット経由の呼び出しフックを 1 回だけ行う。
pub fn call_target_virtual(
    target_present: bool,
    call: &mut dyn FnMut(),
) {
    if target_present {
        call();
    }
}

/// 補間器差し替え本体。同一補間器なら何もしない。旧補間器が
/// あれば参照を減らし 0 で削除フックを呼び、新補間器を保持
/// して参照を増やす。
pub fn set_controller_interpolator(
    state: &mut SingleInterpControllerState,
    new: Option<RefCounted>,
    delete_old: &mut dyn FnMut(),
) {
    if state.interpolator == new {
        return;
    }
    if let Some(mut old) = state.interpolator.take() {
        if old.dec_ref() {
            delete_old();
        }
    }
    state.interpolator = new;
    if let Some(n) = state.interpolator.as_mut() {
        n.inc_ref();
    }
}

/// 有効時刻範囲の設定本体。補間器があるときだけ設定フックを
/// 開始時刻と最大距離で呼ぶ。
pub fn set_active_time_range(
    state: &SingleInterpControllerState,
    start_time: f32,
    max_distance: f32,
    apply: &mut dyn FnMut(f32, f32),
) {
    if state.interpolator.is_some() {
        apply(start_time, max_distance);
    }
}

/// キー時刻更新本体。管理側制御なら即座に戻る。そうでなければ
/// コントローラ時刻を進め、補間器があるとき開始・終了キー時刻
/// を取得して下限・上限へ書き込む。
pub fn update_key_times(
    state: &mut SingleInterpControllerState,
    advance: &mut dyn FnMut(),
    begin_end: &mut dyn FnMut() -> (f32, f32),
) {
    if state.manager_controlled {
        return;
    }
    advance();
    if state.interpolator.is_some() {
        let (lo, hi) = begin_end();
        state.lo_key_time = lo;
        state.hi_key_time = hi;
    }
}

/// 複製処理本体。基底の複製処理を呼び、補間器があれば補間器の
/// 複製処理フックを呼ぶ。
pub fn process_clone_single_interp(
    state: &SingleInterpControllerState,
    base_clone: &mut dyn FnMut(),
    interp_clone: &mut dyn FnMut(),
) {
    base_clone();
    if state.interpolator.is_some() {
        interp_clone();
    }
}

/// バイナリ読み込みのリンク本体。基底読み込みフックの後、
/// ストリームのリンク読み込みフックへ補間器を渡す。
pub fn load_binary_single_interp(
    state: &SingleInterpControllerState,
    base_load: &mut dyn FnMut(),
    link_load: &mut dyn FnMut(bool),
) {
    base_load();
    link_load(state.interpolator.is_some());
}

/// 値の照合本体。ホルダの照合値が引数の値と等しければ 0、
/// そうでなければ既定の戻り値センチネルを返す。
pub fn holder_value_index(state: &SingleInterpControllerState, value: i32, sentinel: i16) -> i16 {
    if state.holder_key == value {
        return 0;
    }
    sentinel
}

/// 閲覧文字列配列のモデル。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ViewerStringArray {
    /// 格納済み文字列。
    pub entries: Vec<String>,
    /// 容量。
    pub capacity: u16,
    /// 伸長量。
    pub grow_by: u16,
}

impl ViewerStringArray {
    /// 末尾へ 1 件追加する。インデックスが容量以上なら容量を
    /// インデックス + 伸長量へ広げてから格納する。
    pub fn add(&mut self, value: String) {
        let idx = self.entries.len() as u16;
        if idx >= self.capacity {
            self.capacity = idx + self.grow_by;
        }
        self.entries.push(value);
    }
}

/// 閲覧文字列書き出し本体。管理側制御フラグの書き出しフック、
/// 見出し文字列の追加、補間器があるときの補間器側書き出し
/// フックの順に進む。
pub fn write_viewer_strings_single_interp(
    state: &SingleInterpControllerState,
    array: &mut ViewerStringArray,
    write_flag: &mut dyn FnMut(&mut ViewerStringArray),
    header: String,
    interp_write: &mut dyn FnMut(&mut ViewerStringArray),
) {
    write_flag(array);
    array.add(header);
    if state.interpolator.is_some() {
        interp_write(array);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn destroy_clears_flag_bit() {
        let mut s = SingleInterpControllerState { flags: 0xffff, ..Default::default() };
        destroy_single_interp_controller(&mut s, &mut || {});
        assert_eq!(s.flags, 0xffdf);
    }

    #[test]
    fn set_interpolator_swaps_with_refcounts() {
        let mut s = SingleInterpControllerState {
            interpolator: Some(RefCounted { ref_count: 1, deleted: false }),
            ..Default::default()
        };
        let mut deleted = false;
        set_controller_interpolator(
            &mut s,
            Some(RefCounted { ref_count: 0, deleted: false }),
            &mut || deleted = true,
        );
        assert!(deleted);
        assert_eq!(s.interpolator.unwrap().ref_count, 1);
        // 同一への差し替えは何もしない。
        let same = s.interpolator;
        set_controller_interpolator(&mut s, same, &mut || panic!("must not delete"));
        assert_eq!(s.interpolator.unwrap().ref_count, 1);
    }

    #[test]
    fn update_key_times_skips_when_manager_controlled() {
        let mut s = SingleInterpControllerState {
            manager_controlled: true,
            interpolator: Some(RefCounted { ref_count: 1, deleted: false }),
            ..Default::default()
        };
        update_key_times(&mut s, &mut || panic!("no advance"), &mut || panic!("no query"));
        let mut s2 = SingleInterpControllerState {
            interpolator: Some(RefCounted { ref_count: 1, deleted: false }),
            ..Default::default()
        };
        update_key_times(&mut s2, &mut || {}, &mut || (1.25, 9.5));
        assert_eq!((s2.lo_key_time, s2.hi_key_time), (1.25, 9.5));
    }

    #[test]
    fn holder_index_and_array_growth() {
        let s = SingleInterpControllerState { holder_key: 42, ..Default::default() };
        assert_eq!(holder_value_index(&s, 42, -7), 0);
        assert_eq!(holder_value_index(&s, 1, -7), -7);
        let mut a = ViewerStringArray { entries: vec![], capacity: 1, grow_by: 4 };
        a.add("x".into());
        a.add("y".into());
        assert_eq!(a.capacity, 5);
        assert_eq!(a.entries.len(), 2);
    }
}
