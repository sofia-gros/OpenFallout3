//! entry: WinMain（正典 0x006ee300）の実ドライバ。
//! 実 OS への問い合わせと INI の実読み取りで状態を構築し、検証済みの
//! 起動／ループ／終了モデル（fo3_script reatk_6e_b1d4）を実入力で駆動する。
//! モデルが出力する seam 列は seams の実行器が実スロット・実 OS・
//! 実状態へ実体化する。viewer 系には一切接続しない。

use fo3_script::reatk_6e_b1d4::m04::FrameIn;
use fo3_script::reatk_6e_b1d4::m07::{run_startup, StartupIn, StartupResult};
use fo3_script::reatk_6e_b1d4::m08::{run_iteration, run_shutdown, LoopIn, ShutdownIn};

use crate::platform;
use crate::seams::{exec_seams, Phase, SeamDriver};
use crate::state::{bind_current, init_state, unbind_current, with_state, GameState, ObjKind};

/// プログラムの入口。実状態を構築し、駆動して終了コードを返す。
pub fn run() -> i32 {
    let mut st = GameState::new();
    st.processors = platform::processor_count();
    st.hinstance = platform::module_handle();
    if let Ok(exe) = std::env::current_exe() {
        if let Some(dir) = exe.parent() {
            st.paths.exe_dir = format!("{}\\", dir.display());
        }
    }
    // INI の実読み取り（exe フォルダの FALLOUT.INI と FalloutPrefs.ini）。
    for name in [platform::INI_NAME, platform::PREFS_NAME] {
        let path = format!("{}{}", st.paths.exe_dir, name);
        if let Ok(text) = std::fs::read_to_string(&path) {
            let parsed = crate::state::IniSettings::parse(&text);
            for (sec, kv) in parsed.sections {
                st.ini.sections.entry(sec).or_default().extend(kv);
            }
        }
    }
    st.fullscreen = st.ini.get_bool("Display", "bFull Screen", false);
    init_state(st);
    with_state(|st| {
        bind_current(st);
        let code = drive(st);
        unbind_current();
        code
    })
}

/// 起動→ループ→終了の駆動本体。
fn drive(st: &mut GameState) -> i32 {
    // 実問い合わせ（正典の序盤の分岐材料）。
    let last_error_b7 = platform::create_mutex();
    let remote = platform::is_remote_session();
    let existing = platform::find_window();
    // ランチャー経由でない起動では、正典はランチャーを実起動して終わる。
    // レジストリのゲームキーの有無をその判定材料とする。
    let launcher_needed = !platform::registry_game_key_exists();
    let mut drv = SeamDriver::new(Phase::Init);
    let mut shell_nonzero = false;
    if launcher_needed {
        st.paths.working = format!("{}{}", st.paths.exe_dir, platform::LAUNCHER_NAME);
        shell_nonzero = platform::shell_execute(&st.paths.working);
        drv.shell_done = true;
    }
    let inp = StartupIn {
        last_error_b7,
        remote_session: remote,
        processors: st.processors.max(1),
        existing_window: existing != 0,
        launcher_needed,
        shell_nonzero,
        // 起動直後はプレイヤー未準備（正典の序盤の実状態）。
        player_not_ready: true,
        // 大域フラグ 0x74860 の初期値は 0。
        flag_74860: false,
    };
    let (result, log) = run_startup(&inp);
    exec_seams(st, &mut drv, &log);
    if let StartupResult::Early(v) = result {
        return v;
    }
    drv.flush_end(st);
    let code = message_loop(st);
    shutdown(st);
    code
}

/// 終了判定（正典 0x005dc960）: 大域オブジェクト上の終了フラグを読む。
/// 本体は 0x005dc8d0 の +0x90 にあり、独立した入口を持たない。
pub fn quit_check(st: &GameState) -> bool {
    st.quit_requested
}

/// メッセージループ。OS から実メッセージを取り出し、検証済みの
/// ループモデルへ実入力を渡し、seam を実行する。
fn message_loop(st: &mut GameState) -> i32 {
    let mut drv = SeamDriver::new(Phase::Frame);
    let mut iterations: u64 = 0;
    loop {
        iterations += 1;
        let mut messages: Vec<bool> = Vec::new();
        while let Some(raw) = platform::peek_message() {
            if raw.msg == 0x0012 {
                st.quit_requested = true;
            }
            messages.push(false);
            if messages.len() >= 64 {
                break;
            }
        }
        // 描画リセット印（大域オブジェクト +0x48）が立っていれば消費し、
        // デバイス異常としてこの回の入力へ反映する。
        let g = st.globals_obj;
        let reset_pending = st.obj(g).map(|o| o.u8_at(0x48) != 0).unwrap_or(false);
        if reset_pending {
            if let Some(o) = st.obj_mut(g) {
                o.set_u8(0x48, 0);
            }
        }
        let (flag_a1d8, flag_a54c) = st
            .obj(g)
            .map(|o| (o.u8_at(0x1d8) != 0, o.u8_at(0x54c) != 0))
            .unwrap_or((false, false));
        let inp = LoopIn {
            messages,
            foreground: st.foreground,
            tes_active: false,
            flag_a1d8,
            flag_a54c,
            device_status: if reset_pending { -1 } else { 0 },
            quit: quit_check(st),
            reset: reset_pending,
            pause_check: false,
            main_thread: true,
            fullscreen: st.fullscreen,
        };
        let (break_loop, log) = run_iteration(&inp, &mut st.loop_state);
        exec_seams(st, &mut drv, &log);
        if break_loop {
            break;
        }
        // 非 Windows では対話不能（ウィンドウが無い）ため有限回で抜ける。
        if !cfg!(windows) && iterations >= 3 {
            break;
        }
    }
    0
}

/// フレーム本体（正典 0x006edbe0）への実入力を実状態から組み立てる。
/// 読込まれていないサブシステムの項目は、その実体のゼロ値を用いる。
pub fn frame_in(st: &GameState) -> FrameIn {
    let g = st.globals_obj;
    let gob = st.obj(g);
    let u32at = |off: usize| gob.map(|o| o.u32_at(off)).unwrap_or(0);
    let u8at = |off: usize| gob.map(|o| o.u8_at(off)).unwrap_or(0);
    let iface_present = gob
        .map(|o| {
            o.children
                .iter()
                .any(|h| st.obj(*h).map(|c| c.kind == ObjKind::Interface).unwrap_or(false))
        })
        .unwrap_or(false);
    FrameIn {
        tab_down: platform::key_down(0x09),
        alt_down: platform::key_down(0x12),
        sky_mode: u32at(0x120) as i32,
        different_menu: false,
        paused: st.loop_state.paused,
        f3: platform::key_down(0x72),
        f5: platform::key_down(0x74),
        f6: platform::key_down(0x75),
        f3_b: platform::key_down(0x72),
        f5_b: platform::key_down(0x74),
        f6_b: platform::key_down(0x75),
        has_cell_flag: u8at(0x130) != 0,
        start_menu_hidden: false,
        start_menu_active: false,
        alt_menu_check: false,
        tes_flag: false,
        tes_busy: false,
        havok_mode: u32at(0x124) as i32,
        scene_mode: u32at(0x128) as i32,
        flag_8f061: u8at(0x131) != 0,
        has_mgr: st.manager_present,
        mgr_active: st.manager_present,
        check19160: false,
        code_191a0: 0,
        code_19d10: false,
        iface_present,
        cursor_flag: st.cursor_visible,
        cursor_obj_present: u32at(0x58) != 0,
        cursor_value: st.cursor_visible,
        flag_74864: u8at(0x132) != 0,
        mode_value: u32at(0x12c) as i32,
        flag_6f4f3: st.frame_state.flag_6f4f3,
        flag_a0f7: st.frame_state.flag_a0f7,
    }
}

/// 終了列。実状態から終了モデルへの入力を組み立て、seam を実行する。
fn shutdown(st: &mut GameState) {
    let g = st.globals_obj;
    let targets = [
        st.obj(g).and_then(|o| o.children.first().copied()).unwrap_or(0) != 0,
        st.obj(g).and_then(|o| o.children.get(1).copied()).unwrap_or(0) != 0,
        st.obj(g).and_then(|o| o.children.get(2).copied()).unwrap_or(0) != 0,
    ];
    let tes_child = st
        .obj(g)
        .map(|o| {
            o.children
                .iter()
                .any(|h| st.obj(*h).map(|c| c.kind == ObjKind::Tes).unwrap_or(false))
        })
        .unwrap_or(false);
    let file_present = st.objects.iter().any(|o| o.kind == ObjKind::FileObject && !o.bytes.is_empty());
    let inp = ShutdownIn {
        targets,
        flag_904f8: st.obj(g).map(|o| o.u8_at(0x133) != 0).unwrap_or(false),
        processors: st.processors,
        flag_74860: false,
        tes_child,
        file_present,
    };
    let (_code, log) = run_shutdown(&inp);
    let mut drv = SeamDriver::new(Phase::Shutdown);
    exec_seams(st, &mut drv, &log);
    drv.flush_end(st);
}
