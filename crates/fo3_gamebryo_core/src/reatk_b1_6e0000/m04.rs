//! 第一群その4: 順序が本質の処理列。副作用はイベントログ seam で受け、順序と回数を保つ。

/// 0x006e2770: 仮想スロット16個を番号順に全て呼ぶ。
pub fn virtual_sequence(call: &mut dyn FnMut(&str)) {
    call("slot00");
    call("slot04");
    call("slot08");
    call("slot0c");
    call("slot10");
    call("slot14");
    call("slot18");
    call("slot1c");
    call("slot20");
    call("slot24");
    call("slot28");
    call("slot2c");
    call("slot30");
    call("slot34");
    call("slot38");
    call("slot3c");
}

/// 0x006e41c0: 基底の開処理のあと、管理者へコールバック6個をオフセット順に登録し、
/// ハンドラ設定→開始（引数つき）の順に呼ぶ。コールバック実体は未同定のため登録イベントとして表す。
pub fn menu_open(arg: i32, event: &mut dyn FnMut(String)) {
    event("base_open".to_string());
    event("assign:20".to_string());
    event("assign:24".to_string());
    event("assign:28".to_string());
    event("assign:2c".to_string());
    event("assign:30".to_string());
    event("assign:34".to_string());
    event("set_handler".to_string());
    event(format!("start:{}", arg));
}

/// 0x006e1d50: 内側→外側の順に生成して大域へ登録し、初期化呼び出し、通知 (0,0,0) の順。
pub fn globals_init(event: &mut dyn FnMut(&str)) {
    event("create_inner");
    event("create_outer");
    event("register_global");
    event("init_call");
    event("notify:0,0,0");
}

/// 0x006e5080: モード2のときだけ終了列を実行する。
/// 管理者の有無で分岐する箇所と、無条件に管理者を触る箇所（原典では管理者が無いと無効参照。
/// 一致対象外として記録のみで、イベント列としては無条件に記録する）を原典の順序どおりに並べる。
/// 取得系は原典どおり2回呼ぶ（get_b / get_b2）。
pub fn shutdown_sequence(mode: i32, manager_present: bool, target_present: bool, event: &mut dyn FnMut(&str)) {
    if mode != 2 {
        return;
    }
    event("call_2360");
    if manager_present {
        event("mgr_2820");
    }
    event("g_call");
    event("mgr_flag");
    event("mgr_2840");
    event("get_b");
    event("b_call");
    event("get_b2");
    event("c_v2");
    event("beb00");
    event("mgr2_v2");
    event("call_57f80");
    if target_present {
        event("delete_d");
    }
    event("clear_d");
    event("e_v2");
    if manager_present {
        event("mgr_2820");
    }
}

/// 大域解放の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct GlobalReleaseState {
    pub global: Option<u32>,
    pub flag: bool,
    pub state_flag: bool,
    pub state_value: f32,
}

/// 0x006e82d0: 大域があれば所有者へ渡して空にし、状態フラグが立っていれば値を 0 にしてから
/// フラグを落とす。最後に大域フラグを必ず 0 にする。所有者へ渡す際の参照解放もイベントで表す。
pub fn release_global(state: &mut GlobalReleaseState, event: &mut dyn FnMut(&str)) {
    if state.global.is_some() {
        event("release_to_owner");
        state.global = None;
        event("release_ref");
        if state.state_flag {
            state.state_value = 0.0;
        }
        state.state_flag = false;
    }
    state.flag = false;
}

/// 0x006eaef0: 描画スレッド状態を 33 に差し替えて場面設定列を実行し、最後に元の値へ戻す。
/// 戻り値は復元された元の値。内側オブジェクトの有無は管理器取得の分岐にだけ効く（原典式どおり）。
pub fn scene_setup(saved: i32, inner_present: bool, flag: bool, event: &mut dyn FnMut(&str)) -> i32 {
    event("tls_set:33");
    event("bind_a");
    event("read_inner");
    event("set_scene_b");
    if inner_present {
        event("read_manager");
    } else {
        event("read_manager_null");
    }
    event("mgr_e");
    event("a_68a0");
    event("mgr_g");
    if flag {
        event("stencil_new_config");
        event("stencil_apply");
    }
    event("update_a");
    event("b_68a0");
    event("update_b");
    event("release_a");
    event("release_inner");
    event("tls_restore");
    saved
}

/// 登録配列の状態。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegArray {
    pub items: Vec<Option<u32>>,
    pub capacity: u32,
    pub size: u32,
    pub used: u32,
    pub grow_by: u32,
}

/// 0x006e3130 相当（0x006e3c00 の本体内に定義されていた設定ヘルパー。対象行としては数えない）:
/// 使用中カウントを原典の分岐どおりに増減してから代入する。
pub fn reg_set_at(array: &mut RegArray, index: u32, value: Option<u32>) {
    if index >= array.size {
        array.size = (index + 1) as u16 as u32;
        if value.is_some() {
            array.used += 1;
        }
    } else if value.is_some() {
        if array.items[index as usize].is_none() {
            array.used += 1;
        }
    } else if array.items[index as usize].is_some() {
        array.used -= 1;
    }
    let idx = index as usize;
    if array.items.len() <= idx {
        array.items.resize(idx + 1, None);
    }
    array.items[idx] = value;
}

/// 0x006e3c00: ロックを取り、有効なら参照を増やした値を配列末尾へ追加（必要なら拡張）し、ロックを戻す。
pub fn registry_append(
    object: Option<u32>,
    enabled: bool,
    array: &mut RegArray,
    grow: &mut dyn FnMut(u32) -> u32,
    event: &mut dyn FnMut(&str),
) {
    event("lock");
    if enabled {
        event("ref_inc");
        let size = array.size;
        if size >= array.capacity {
            let new_capacity = grow(size + array.grow_by);
            array.capacity = new_capacity;
            let msg = format!("grow:{}", new_capacity);
            event(&msg);
        }
        reg_set_at(array, size, object);
    }
    event("release_lock");
}

/// 0x006fcd30: パッケージ生成列。取得→初期化→フラグ消去→記述子生成・登録・解放→
/// 位置生成・登録→種別設定→位置設定2回→データ添付（あれば）→変換値の設定→位置解放→更新→導入。
pub fn package_setup(has_data: bool, event: &mut dyn FnMut(&str)) {
    event("get_package:14");
    event("pkg_init:14");
    event("flags_clear6");
    event("new_descriptor");
    event("desc_bind");
    event("pkg_add_desc");
    event("desc_release");
    event("desc_free");
    event("new_location");
    event("pkg_set_location");
    event("pkg_type:41");
    event("loc_set0:0");
    event("loc_bind");
    if has_data {
        event("pkg_attach_data");
    }
    event("convert");
    event("dest_set");
    event("loc_release");
    event("loc_free");
    event("refresh");
    event("install:true,true");
}

/// 0x006f3820: 更新確認。システム更新なら即終了。そうでなければダウンロード先に
/// 更新実行ファイル名を足して変換し、起動できればシェル実行してフラグを立てる（戻り値）。
/// コピー失敗時に未初期化バッファを読む分岐は原典では未定義動作のため、空パスとして記録する。
pub fn update_check(
    system_update: bool,
    hr: i32,
    download_path: String,
    copy_ok: bool,
    launcher_present: bool,
    launch_result: i32,
    event: &mut dyn FnMut(String),
) -> bool {
    if system_update {
        return false;
    }
    let mut path = String::new();
    if hr >= 0 && copy_ok {
        path = download_path;
        path.push('\\');
        path.push_str("FalloutUpdate.exe");
    }
    event(format!("convert:{}", path));
    if launcher_present && launch_result != 0 {
        event("shell_execute".to_string());
        return true;
    }
    false
}
