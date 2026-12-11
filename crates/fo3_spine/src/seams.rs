//! seam 実行器: 検証済みモデルが出力する seam 列を、実スロット呼出・
//! 生成済みコード・プラットフォーム操作・状態操作へ実体化する。
//! seam 名に VA が埋まるものは背骨スロット（無ければ生成表）へ、
//! memctx 系はメモリ文脈へ、それ以外は名前付きの実操作へ振り分ける。
//! モデルの seam 語彙に現れない背骨スロットは、正典順のアンカー表に
//! 従って本来の位置で割り込ませ、全スロットの実行を保証する。

use std::collections::HashSet;

use crate::platform;
use crate::state::{GameState, ObjKind};

/// 起動列の割り込み表: (割り込むスロット VA, その直前に来る seam の VA)。
/// アンカー 0 は列の末尾を表す。正典順（wiring::INIT_SEQUENCE）と
/// 起動モデル（0x006ee300 前半）の seam 語彙から機械的に導出した。
pub static INIT_FILL: &[(u32, u32)] = &[
    (0x006e4c30, 0x004766a0), (0x007f92a0, 0x0089f850), (0x007f9140, 0x0089f850),
    (0x00404eb0, 0x00432f70), (0x006ecb50, 0x0048fb40), (0x00539ff0, 0x0048fb40),
    (0x004302c0, 0x0048fb40), (0x00491390, 0x0048fb40), (0x0043b7a0, 0x0048fb40),
    (0x0048fee0, 0x0048fb40), (0x00bce1f0, 0x00bce5f0), (0x006e4be0, 0x00bce5f0),
    (0x00bccee0, 0x00bce5f0), (0x00bc8140, 0x00bc7cc0), (0x006e9720, 0x006e4240),
    (0x00617ca0, 0x006e4240), (0x006eb130, 0x006e4170), (0x006eb0c0, 0x006e4170),
    (0x006eb1a0, 0x00724a80), (0x0044f4b0, 0x00609220), (0x005e9ad0, 0x005e31d0),
];

/// 終了列の割り込み表（同上、wiring::SHUTDOWN_SEQUENCE と終了モデルから）。
pub static SHUT_FILL: &[(u32, u32)] = &[
    (0x00af0de0, 0x0084c0d0), (0x005e9ad0, 0x005e9a60), (0x0044f4b0, 0x00609300),
    (0x00bce1f0, 0x0059b5f0), (0x00bccee0, 0x00539fa0), (0x00491390, 0x00539fa0),
];

/// 実行段階（割り込み表の選択に使う）。
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Phase {
    /// 起動列。
    Init,
    /// 終了列。
    Shutdown,
    /// フレーム内（割り込みなし）。
    Frame,
}

/// seam 駆動の状態: 実行済みスロットと段階を保持する。
pub struct SeamDriver {
    /// 実行済みの背骨スロット VA。
    pub executed: HashSet<u32>,
    /// 現在の段階。
    pub phase: Phase,
    /// シェル実行を実施済みか（entry が先行実施した場合に立てる）。
    pub shell_done: bool,
}

impl SeamDriver {
    /// 駆動状態を作る。
    pub fn new(phase: Phase) -> Self {
        SeamDriver { executed: HashSet::new(), phase, shell_done: false }
    }

    fn fill_table(&self) -> &'static [(u32, u32)] {
        match self.phase {
            Phase::Init => INIT_FILL,
            Phase::Shutdown => SHUT_FILL,
            Phase::Frame => &[],
        }
    }

    /// アンカー VA の直前に割り込むスロットを正典順で実行する。
    fn flush_before(&mut self, st: &mut GameState, anchor: u32) {
        let table = self.fill_table();
        for (va, anch) in table {
            if *anch == anchor && !self.executed.contains(va) {
                self.run_slot(st, *va);
            }
        }
    }

    /// 段階の末尾に残った割り込みスロットを全て実行する。
    pub fn flush_end(&mut self, st: &mut GameState) {
        let table = self.fill_table();
        for (va, _) in table {
            if !self.executed.contains(va) {
                self.run_slot(st, *va);
            }
        }
    }

    /// 背骨スロットを VA で実行し、実行済みに記録する。
    pub fn run_slot(&mut self, _st: &mut GameState, va: u32) {
        if crate::dispatch::call_va(va) {
            self.executed.insert(va);
        }
    }
}

/// seam 名から VA を取り出す（末尾の16進サフィックス、6〜8桁のみ）。
fn va_of(name: &str) -> Option<u32> {
    let suf = name.rsplit('_').next()?;
    if (6..=8).contains(&suf.len()) && suf.chars().all(|c| c.is_ascii_hexdigit()) {
        let v = u32::from_str_radix(suf, 16).ok()?;
        if v < 0x0100_0000 {
            return Some(v);
        }
    }
    None
}

/// seam 列を順に実行する。
pub fn exec_seams(st: &mut GameState, drv: &mut SeamDriver, seams: &[&str]) {
    for name in seams {
        exec_seam(st, drv, name);
    }
}

/// seam を1件実行する。
pub fn exec_seam(st: &mut GameState, drv: &mut SeamDriver, name: &str) {
    // memctx 系はメモリ文脈の実操作。
    match name {
        "memctx_eb0" | "memctx_f70" => {
            st.memctx.push_scope();
            return;
        }
        "memctx_f00" | "memctx_f00_18" | "memctx_f00_13" | "memctx_f00_d" => {
            st.memctx.pop_scope();
            return;
        }
        "memctx_end" => {
            st.memctx.scope_depth = 0;
            return;
        }
        _ => {}
    }
    // VA を含む seam はスロット／生成コードへ。
    if let Some(va) = va_of(name) {
        drv.flush_before(st, va);
        if crate::dispatch::has_slot(va) {
            drv.run_slot(st, va);
        } else {
            crate::gentable::exec_generated(va, &mut st.env);
        }
        return;
    }
    // 名前付きの実操作。
    exec_named(st, drv, name);
}

/// 名前付き seam の実操作。記録のみで済むもの（入力計算で実施済みの
/// 問い合わせ、サブシステム内部の呼出）は状態を変えずに戻る。
fn exec_named(st: &mut GameState, drv: &mut SeamDriver, name: &str) {
    match name {
        // 起動前半: 対話とウィンドウ。
        "msgbox_already" => platform::message_box(platform::MSG_ALREADY_RUNNING, platform::MSG_CAPTION),
        "msgbox_remote" => platform::message_box(platform::MSG_REMOTE_SESSION, platform::MSG_CAPTION),
        "set_foreground" => {
            let hwnd = platform::find_window();
            if hwnd != 0 {
                platform::set_foreground(hwnd);
            }
        }
        "register_class" => {
            platform::register_game_class(st.hinstance);
        }
        "create_window" => {
            let w = st.ini.get_i32("Display", "iSize W", i32::MIN);
            let h = st.ini.get_i32("Display", "iSize H", i32::MIN);
            st.hwnd = platform::create_window(st.hinstance, w, h);
        }
        "build_launch_path" => {
            st.paths.working = format!("{}{}", st.paths.exe_dir, platform::LAUNCHER_NAME);
        }
        "shell_execute" => {
            if !drv.shell_done {
                let path = st.paths.working.clone();
                platform::shell_execute(&path);
                drv.shell_done = true;
            }
        }
        // 起動前半: オブジェクトの実生成と破棄の対。
        "alloc_globals" | "construct_globals" => {
            if st.globals_obj == 0 {
                st.globals_obj = st.alloc_obj(ObjKind::Globals, 0x2000);
            }
        }
        "alloc_iface" | "construct_iface" => {
            let h = st.alloc_obj(ObjKind::Interface, 0x400);
            let g = st.globals_obj;
            if let Some(o) = st.obj_mut(g) {
                o.children.push(h);
            }
        }
        "alloc_file" | "construct_file" => {
            st.alloc_obj(ObjKind::FileObject, 0x200);
        }
        "alloc_tag3b" => {
            st.memctx.alloc(0x3b);
        }
        "build_path" | "build_path_a" | "build_path_b" | "build_path_c" => {
            if st.paths.working.is_empty() {
                st.paths.working = st.paths.exe_dir.clone();
            }
        }
        "set_running1" => st.running = true,
        "set_running0" => st.running = false,
        "manager_stop" | "manager2_stop" | "manager3_stop" => st.manager_present = false,
        "audio_manager_stop" => st.audio = None,
        // ループ: フレーム本体とスリープ。
        "main_loop_frame" => {
            drv.run_slot(st, crate::wiring::FRAME_VA);
        }
        "sleep50" => platform::sleep_ms(50),
        // 終了列: 対象オブジェクトの解放。
        "clear_target1" | "clear_target2" | "clear_target3" => {
            let idx = (name.as_bytes()[12] - b'1') as usize;
            let g = st.globals_obj;
            let target = st.obj(g).and_then(|o| o.children.get(idx).copied()).unwrap_or(0);
            if let Some(o) = st.obj_mut(target) {
                o.bytes.clear();
                o.children.clear();
            }
        }
        "clear_f6e04c" => {
            st.env.set_fix::<u32>(0x00f6_e04c, 0);
        }
        "delete_globals" => {
            let g = st.globals_obj;
            if let Some(o) = st.obj_mut(g) {
                o.bytes.clear();
                o.children.clear();
            }
            st.globals_obj = 0;
        }
        "delete_iface" | "delete_tes" | "delete_file" => {
            let g = st.globals_obj;
            if let Some(o) = st.obj_mut(g) {
                if let Some(h) = o.children.pop() {
                    if let Some(t) = st.obj_mut(h) {
                        t.bytes.clear();
                        t.children.clear();
                    }
                }
            }
        }
        // フレーム: 状態へ効く操作。
        "refresh_flags1" | "refresh_flags2" => {
            let g = st.globals_obj;
            let b = st.obj(g).map(|o| o.u8_at(0x100)).unwrap_or(0);
            st.loop_state.globals_first_byte = b;
        }
        "camera_set_viewport" => {
            let g = st.globals_obj;
            if let Some(o) = st.obj(g) {
                let w = o.u32_at(0x40);
                let _ = w;
            }
            st.render_globals.camera = st.globals_obj;
        }
        "set_cursor_visible" => {
            let show = st.cursor_visible;
            platform::show_cursor(show);
        }
        "create_cursor_obj" => {
            let g = st.globals_obj;
            let has = st.obj(g).map(|o| o.u32_at(0x58) != 0).unwrap_or(false);
            if !has {
                let h = st.alloc_obj(ObjKind::Generic, 0x80);
                if let Some(o) = st.obj_mut(g) {
                    o.set_u32(0x58, h);
                }
            }
        }
        "cursor_set_unk074" | "cursor_set_unk078" => {
            let g = st.globals_obj;
            let cur = st.obj(g).map(|o| o.u32_at(0x58)).unwrap_or(0);
            let mode4 = st.frame_state.mode4 as u32;
            if let Some(o) = st.obj_mut(cur) {
                let off = if name.ends_with("074") { 0x74 } else { 0x78 };
                o.set_u32(off, mode4);
            }
        }
        _ => {
            // 記録のみ: 問い合わせ済みの項目とサブシステム内部の呼出。
        }
    }
}
