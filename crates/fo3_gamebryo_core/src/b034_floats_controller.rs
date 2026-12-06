//! 浮動小数列コントローラ群（整形文字列、スタブ生成、複製、生成、破棄、
//! 更新、読み込み、メンバ複製）の下書き。
//!
//! 割り当てやストリーム操作は名前つきシームで表し、順序はトレースどおり。
//! 空文字列センチネルは 0 ハンドルで表す。

/// 整形済み文字列の保持者。
#[derive(Debug, Clone, PartialEq, Eq, Default)]
pub struct FormattedName {
    /// 現在の文字列（センチネルと一致する場合は未整形）。
    pub stored: String,
    /// 接頭辞（無ければ整形しない）。
    pub prefix: Option<String>,
    /// 添字。
    pub index: i32,
}

impl FormattedName {
    /// 整形済み文字列の取得。センチネルでなければそのまま返し、
    /// センチネルなら一度空に戻してから「接頭辞[添字]」で作り直す。
    pub fn get_formatted(&mut self, sentinel: &str) -> String {
        if self.stored != sentinel {
            return self.stored.clone();
        }
        self.stored = String::new();
        if let Some(prefix) = &self.prefix {
            // 作業バッファ経由の整形（確保→整形→格納→解放）を文字列で表す。
            let buf = format!("{}[{}]", prefix, self.index);
            self.stored = buf;
        }
        self.stored.clone()
    }
}

/// 補間スタブ。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct InterpStub {
    /// 生成時に評価された値。
    pub value: f32,
}

/// スタブ生成。0x18 バイト割り当てに成功した場合だけ、評価シームの
/// 値で初期化したスタブを返す。
pub fn create_interp_stub(
    alloc: impl FnOnce(u32) -> Option<InterpStub>,
    value_at: impl FnOnce() -> f32,
) -> Option<InterpStub> {
    let mut p = alloc(0x18)?;
    p.value = value_at();
    Some(p)
}

/// 浮動小数列コントローラのオブジェクト表現。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct FloatsControllerObject {
    /// 仮想関数表タグが設定済みか。
    pub vtable_set: bool,
    /// オフセット 0x40 のフィールド。
    pub field40: i32,
    /// オフセット 0x44 のフィールド（空タグ = 0）。
    pub field44: u32,
}

/// 複製（部分着地）。割り当て→時刻コントローラ初期化→表タグと
/// 2フィールドの初期値→メンバ複製→0x40 フィールドの写し、の順。
pub fn clone_floats_controller(
    source_field40: i32,
    alloc: impl FnOnce(u32) -> Option<FloatsControllerObject>,
    init_time_controller: impl FnOnce(&mut FloatsControllerObject),
    copy_member_data: impl FnOnce(&mut FloatsControllerObject),
) -> Option<FloatsControllerObject> {
    let mut obj = alloc(0x48)?;
    init_time_controller(&mut obj);
    obj.vtable_set = true;
    obj.field40 = -1;
    obj.field44 = 0;
    copy_member_data(&mut obj);
    obj.field40 = source_field40;
    Some(obj)
}

/// 新規生成。割り当て→初期化→表タグ→0x40 へ -1、0x44 へ空タグ。
pub fn create_floats_controller(
    alloc: impl FnOnce(u32) -> Option<FloatsControllerObject>,
    init_time_controller: impl FnOnce(&mut FloatsControllerObject),
) -> Option<FloatsControllerObject> {
    let mut obj = alloc(0x48)?;
    init_time_controller(&mut obj);
    obj.vtable_set = true;
    obj.field40 = -1;
    obj.field44 = 0;
    Some(obj)
}

/// 共有ストレージつき破棄。表タグを設定し、ストレージがセンチネルで
/// なければ参照を減らして解放シームを呼び、破棄フラグのビット0が
/// 立っていればメモリ解放シームを呼ぶ。
pub fn destroy_with_storage(
    storage: u64,
    sentinel: u64,
    destroy_flag: u32,
    decrement: impl FnOnce(u64),
    release_storage: impl FnOnce(),
    free_memory: impl FnOnce(),
) {
    if storage != sentinel {
        decrement(storage);
        release_storage();
    }
    if destroy_flag & 1 != 0 {
        free_memory();
    }
}

/// 浮動小数コントローラの更新状態。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct FloatUpdateState {
    /// 管理対象かどうか。
    pub managed: bool,
    /// 最終時刻。
    pub last_time: f32,
    /// 補間器があるか。
    pub has_interpolator: bool,
    /// 補間器が常時更新か。
    pub always_update: bool,
    /// 追加データがあるか。
    pub has_extra_data: bool,
    /// 追加データの添字。
    pub index: u32,
}

/// 更新（部分着地）。管理対象なら大域時刻を取り込み、そうでなければ
/// 時刻チェックを通過した場合だけ、補間器の更新結果を追加データへ書く。
#[allow(clippy::too_many_arguments)]
pub fn update_float_controller(
    state: &mut FloatUpdateState,
    update_time: f32,
    global_time: impl FnOnce() -> f32,
    check_time: impl FnOnce(f32) -> bool,
    interpolate: impl FnOnce(f32) -> Option<f32>,
    set_extra_value: impl FnOnce(u32, f32),
) {
    if state.managed {
        state.last_time = global_time();
    } else if check_time(update_time) {
        if !state.has_interpolator || !state.always_update {
            return;
        }
        if state.has_interpolator {
            if let Some(value) = interpolate(state.last_time) {
                if state.has_extra_data {
                    set_extra_value(state.index, value);
                }
            }
        }
    }
}

/// バイナリ読み込み。基底読み込み→浮動小数1件の読み取り→
/// 版数が閾値未満ならストリーム状態のリセット。
pub fn load_floats_controller(
    base_load: impl FnOnce(),
    read_float: impl FnOnce() -> f32,
    nif_version: u32,
    reset_stream_state: impl FnOnce(),
) -> f32 {
    base_load();
    let value = read_float();
    if nif_version < 0x0A010068 {
        reset_stream_state();
    }
    value
}

/// ストリーム読み込み状態。
#[derive(Debug, Clone, Copy, PartialEq, Default)]
pub struct FloatStreamState {
    /// 読み取り位置。
    pub position: u64,
    /// 現在値。
    pub current_value: f32,
}

/// 第2の読み込み。基底処理のあと、裏付けストリームから4バイト読み、
/// 実際に読めたバイト数だけ位置を進める。
pub fn load_float_value(
    state: &mut FloatStreamState,
    base_load: impl FnOnce(),
    read: impl FnOnce(&mut f32, u32) -> u64,
) {
    base_load();
    let size: u32 = 4;
    let read_now = read(&mut state.current_value, size);
    state.position += read_now;
}

/// 名前ハンドルつきメンバ複製。基底複製のあと、名前ハンドルが異なる
/// 場合だけ、新側を加算・旧側を減算して差し替える（空ハンドルは対象外）。
pub fn copy_member_with_name(
    source_name: u64,
    dest_name: &mut u64,
    empty: u64,
    base_copy: impl FnOnce(),
    increment: impl FnOnce(u64),
    decrement: impl FnOnce(u64),
) {
    base_copy();
    let pc_name = source_name;
    if *dest_name != pc_name {
        if pc_name != empty {
            increment(pc_name);
        }
        let old = *dest_name;
        if old != empty {
            decrement(old);
        }
        *dest_name = pc_name;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn formatted_name_caches() {
        let mut name = FormattedName {
            stored: String::new(),
            prefix: Some("sItem".into()),
            index: 3,
        };
        // 空文字列をセンチネルとして使う。
        assert_eq!(name.get_formatted(""), "sItem[3]");
        assert_eq!(name.get_formatted(""), "sItem[3]");
        let mut plain = FormattedName {
            stored: "ready".into(),
            prefix: None,
            index: 0,
        };
        assert_eq!(plain.get_formatted(""), "ready");
    }

    #[test]
    fn clone_and_create() {
        let obj = clone_floats_controller(
            42,
            |size| {
                assert_eq!(size, 0x48);
                Some(FloatsControllerObject::default())
            },
            |_| {},
            |_| {},
        )
        .unwrap();
        assert!(obj.vtable_set);
        assert_eq!(obj.field40, 42);
        let created = create_floats_controller(|_| Some(FloatsControllerObject::default()), |_| {})
            .unwrap();
        assert_eq!(created.field40, -1);
    }

    #[test]
    fn destroy_order() {
        let log = RefCell::new(Vec::new());
        destroy_with_storage(
            5,
            0,
            1,
            |s| log.borrow_mut().push(format!("dec{s}")),
            || log.borrow_mut().push("rel".into()),
            || log.borrow_mut().push("free".into()),
        );
        assert_eq!(*log.borrow(), vec!["dec5", "rel", "free"]);
        // センチネルなら減算も解放もしない。
        destroy_with_storage(0, 0, 0, |_| panic!("no dec"), || panic!("no rel"), || {
            panic!("no free")
        });
    }

    #[test]
    fn load_version_gate() {
        let reset = RefCell::new(false);
        let v = load_floats_controller(
            || {},
            || 2.5,
            0x0A010067,
            || *reset.borrow_mut() = true,
        );
        assert_eq!(v, 2.5);
        assert!(*reset.borrow());
        let v2 = load_floats_controller(|| {}, || 1.0, 0x0A010068, || panic!("no reset"));
        assert_eq!(v2, 1.0);
    }

    #[test]
    fn name_copy_refcounts() {
        let log = RefCell::new(Vec::new());
        let mut dest = 10u64;
        copy_member_with_name(
            20,
            &mut dest,
            0,
            || {},
            |h| log.borrow_mut().push(format!("inc{h}")),
            |h| log.borrow_mut().push(format!("dec{h}")),
        );
        assert_eq!(dest, 20);
        assert_eq!(*log.borrow(), vec!["inc20", "dec10"]);
    }
}
