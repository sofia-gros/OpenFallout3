//! m02: 値の伝播（0x006fc700）とパッケージ開始（0x006fa340）。

/// 0x006fc700 の seam 群。host は所有者の子オブジェクト（識別子で表す）。
pub struct VoiceFx<'a> {
    /// 子オブジェクトのフィールド値。None = 子なし（null）。
    pub sub_field: &'a mut dyn FnMut() -> Option<i32>,
    /// 現在値から伝播値を計算する。
    pub compute_value: &'a mut dyn FnMut() -> i32,
    /// 現在保持値。
    pub current_value: &'a mut dyn FnMut() -> i32,
    /// 保持値へ書き込む。
    pub set_value: &'a mut dyn FnMut(i32),
    /// 孫オブジェクト識別子。None = なし。
    pub fetch_leaf: &'a mut dyn FnMut() -> Option<usize>,
    /// (対象, 値) を適用する。
    pub apply_to: &'a mut dyn FnMut(usize, i32),
    /// 大域所有者自身のノード。引数は第2ノード要求かどうか。
    pub player_node: &'a mut dyn FnMut(bool) -> usize,
    /// 自身のノード。
    pub self_node: &'a mut dyn FnMut() -> usize,
    /// (ノード, モジュール, モード) からハンドルを引く。0 = なし。
    pub lookup_handle: &'a mut dyn FnMut(usize, usize, i32) -> usize,
    /// (ノード値, 型, モード) の探査。0 以外で真。
    pub probe: &'a mut dyn FnMut(i32, u32, i32) -> i32,
}

/// 0x006fc700: 子が有効な間、計算値を保持値とノード群へ伝播する。
/// 子なし／子フィールド 0 で即帰る（子フィールド取得は2回行う）。
/// arg が偽で現在値と計算値が等しければ帰る。ノード適用は
/// ハンドル有無で1回、探査が真ならハンドル（無ければ 0）でもう1回。
/// 大域所有者自身のときは第2ノードについても同じ適用を繰り返す。
pub fn propagate_voice_value(
    host_present: bool,
    is_player: bool,
    arg: bool,
    module: usize,
    fx: &mut VoiceFx,
) {
    if !host_present {
        return;
    }
    if (fx.sub_field)().is_none() {
        return;
    }
    if (fx.sub_field)() == Some(0) {
        return;
    }
    let value = (fx.compute_value)();
    if !arg {
        if (fx.current_value)() == value {
            return;
        }
    }
    (fx.set_value)(value);
    if let Some(leaf) = (fx.fetch_leaf)() {
        (fx.apply_to)(leaf, value);
    }
    let node = if is_player {
        (fx.player_node)(false)
    } else {
        (fx.self_node)()
    };
    let handle = (fx.lookup_handle)(node, module, 1);
    if handle != 0 {
        (fx.apply_to)(handle, value);
    }
    if (fx.probe)(node as i32, 0xdbfb64, 1) != 0 {
        (fx.apply_to)(handle, value);
    }
    if is_player {
        let node2 = (fx.player_node)(true);
        let handle2 = (fx.lookup_handle)(node2, module, 1);
        if handle2 != 0 {
            (fx.apply_to)(handle2, value);
        }
        if (fx.probe)(node2 as i32, 0xdbfb64, 1) != 0 {
            (fx.apply_to)(handle2, value);
        }
    }
}

/// 0x006fa340 の seam 群。
pub struct DispatchFx<'a> {
    pub proc_reset_a: &'a mut dyn FnMut(),
    pub proc_set_flag: &'a mut dyn FnMut(i32),
    pub proc_reset_b: &'a mut dyn FnMut(),
    /// 現在パッケージ取得（原典では条件式の中で2回呼ばれる）。
    pub current_package: &'a mut dyn FnMut() -> Option<usize>,
    /// 現在パッケージが処理中か。
    pub package_busy_check: &'a mut dyn FnMut(usize) -> bool,
    pub self_notify: &'a mut dyn FnMut(),
    /// 型を指定してパッケージを生成する。
    pub make_package: &'a mut dyn FnMut(i32) -> usize,
    pub package_init: &'a mut dyn FnMut(usize, i32),
    /// パッケージのフラグへビットを立てる。
    pub package_add_flags: &'a mut dyn FnMut(usize, u32),
    pub make_temp_a: &'a mut dyn FnMut() -> usize,
    pub temp_a_set_target: &'a mut dyn FnMut(usize, usize),
    pub package_attach_a: &'a mut dyn FnMut(usize, usize),
    pub drop_temp: &'a mut dyn FnMut(usize),
    pub make_temp_b: &'a mut dyn FnMut() -> usize,
    pub package_attach_b: &'a mut dyn FnMut(usize, usize),
    pub package_set_type: &'a mut dyn FnMut(usize, i32),
    pub package_data_clear: &'a mut dyn FnMut(usize, i32),
    pub package_data_set_target: &'a mut dyn FnMut(usize, usize),
    pub package_data_set_flag: &'a mut dyn FnMut(usize, i32),
    pub proc_begin: &'a mut dyn FnMut(),
    pub proc_set_self: &'a mut dyn FnMut(usize),
    pub self_dispatch: &'a mut dyn FnMut(usize, i32, i32),
    pub manager_notify: &'a mut dyn FnMut(),
}

/// 0x006fa340: 処理中フラグが立っていれば即帰る。プロセスを初期化し、
/// 現在パッケージが処理中なら自身へ通知した後、型 0x22 のパッケージを
/// 組み立て（フラグ |= 6、一時オブジェクト2個を順に取り付けて破棄、
/// 型 0x2a、データ部へ 0／対象／0 を設定）、プロセスへ開始を伝えて
/// パッケージを自身のディスパッチへ渡し、管理者へ通知する。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_target_package(
    busy_flag: u8,
    self_id: usize,
    target: usize,
    fx: &mut DispatchFx,
) {
    if busy_flag != 0 {
        return;
    }
    (fx.proc_reset_a)();
    (fx.proc_set_flag)(1);
    (fx.proc_reset_b)();
    if let Some(current) = (fx.current_package)() {
        if let Some(current2) = (fx.current_package)() {
            let _ = current;
            if (fx.package_busy_check)(current2) {
                (fx.self_notify)();
            }
        }
    }
    let package = (fx.make_package)(0x22);
    (fx.package_init)(package, 0x22);
    (fx.package_add_flags)(package, 6);
    let a = (fx.make_temp_a)();
    (fx.temp_a_set_target)(a, target);
    (fx.package_attach_a)(package, a);
    (fx.drop_temp)(a);
    let b = (fx.make_temp_b)();
    (fx.package_attach_b)(package, b);
    (fx.drop_temp)(b);
    (fx.package_set_type)(package, 0x2a);
    (fx.package_data_clear)(package, 0);
    (fx.package_data_set_target)(package, target);
    (fx.package_data_set_flag)(package, 0);
    (fx.proc_begin)();
    (fx.proc_set_self)(self_id);
    (fx.self_dispatch)(package, 0, 1);
    (fx.manager_notify)();
}
