//! seam バックエンド: モデルが要求する seam 群を実状態・実 OS で実装する。
//! 音響（0x006e9720 の AudioSeams）・ワールド初期化（0x006eb1a0 の
//! InitSeam）・ウィンドウ手続き（0x006e5130）の3系統をここに集約する。

use std::collections::HashMap;
use std::sync::Mutex;

use crate::platform;
use crate::state::{with_state, GameState, ObjKind};

/// 音響システム生成のバックエンド。効果は音響マネージャ実体へ書く。
pub struct AudioBackend<'a> {
    /// 実働状態。
    pub st: &'a mut GameState,
    /// 音響マネージャのハンドル。
    pub obj: u32,
}

impl<'a> fo3_script::reatk_6e_b1d::m01::AudioSeams for AudioBackend<'a> {
    fn link_workers(&mut self) {
        if let Some(o) = self.st.obj_mut(self.obj) {
            o.set_u8(0x20, 1);
        }
    }
    fn wake_first(&mut self) {
        if let Some(o) = self.st.obj_mut(self.obj) {
            o.set_u8(0x21, 1);
        }
    }
    fn wake_second(&mut self) {
        if let Some(o) = self.st.obj_mut(self.obj) {
            o.set_u8(0x22, 1);
        }
    }
    fn current_thread(&mut self) -> u32 {
        platform::current_thread_id()
    }
    fn register_thread(&mut self, id: u32) {
        if let Some(o) = self.st.obj_mut(self.obj) {
            o.set_u32(0x24, id);
        }
    }
    fn init_in_context(&mut self, context: i32, arg: u32) {
        if let Some(o) = self.st.obj_mut(self.obj) {
            o.set_u32(0x28, context as u32);
            o.set_u32(0x2c, arg);
        }
    }
    fn startup_service(&mut self) {
        if let Some(o) = self.st.obj_mut(self.obj) {
            o.set_u8(0x23, 1);
        }
    }
    fn open_menu(&mut self) {
        if let Some(o) = self.st.obj_mut(self.obj) {
            o.set_u8(0x30, 1);
        }
    }
}

/// ワールド初期化のバックエンド。呼出先 VA に生成済み実装があれば
/// 実働 Env の上で実行し、状態操作は実オブジェクトへ反映する。
pub struct InitBackend<'a> {
    /// 実働状態。
    pub st: &'a mut GameState,
    /// スコープ値の積み重ね（scope_init/set/restore の実体）。
    pub scopes: Vec<i32>,
    /// 直近に生成されたプレイヤーのハンドル。
    pub player: u32,
}

impl<'a> InitBackend<'a> {
    /// 生成済み実装があれば VA の関数を実行する。
    fn call_va(&mut self, va: u32) {
        crate::gentable::exec_generated(va, &mut self.st.env);
    }
}

impl<'a> fo3_script::reatk_6e_b1d3::m04::InitSeam for InitBackend<'a> {
    fn scope_init(&mut self, v: i32) {
        self.scopes.push(v);
        self.st.memctx.push_scope();
    }
    fn scope_set(&mut self, v: i32) {
        if let Some(top) = self.scopes.last_mut() {
            *top = v;
        }
    }
    fn scope_restore(&mut self) {
        self.scopes.pop();
        self.st.memctx.pop_scope();
    }
    fn time_43c230(&mut self) -> u32 {
        platform::tick_count()
    }
    fn call_6eaef0(&mut self) {
        self.call_va(0x006eaef0);
    }
    fn manager_78c030(&mut self, object: u32) {
        let g = self.st.globals_obj;
        if let Some(o) = self.st.obj_mut(g) {
            o.children.push(object);
        }
    }
    fn make_438510(&mut self, _table: u32, _other: u32, _object: Option<u32>, _e8: u32, _e4: u32) -> u32 {
        self.st.alloc_obj(ObjKind::Generic, 0x100)
    }
    fn call_434630(&mut self, _id: u32) {
        self.call_va(0x00434630);
    }
    fn call_59b8e0(&mut self, _v: i32) {
        self.call_va(0x0059b8e0);
    }
    fn call_bce3b0(&mut self) {
        self.call_va(0x00bce3b0);
    }
    fn call_4c0c20(&mut self) {
        self.call_va(0x004c0c20);
    }
    fn call_7a9360(&mut self) {
        self.call_va(0x007a9360);
    }
    fn root_8268a0(&mut self, root: u32) {
        let g = self.st.globals_obj;
        if let Some(o) = self.st.obj_mut(g) {
            o.set_u32(0x50, root);
        }
    }
    fn root_8264c0(&mut self, root: u32) {
        let g = self.st.globals_obj;
        if let Some(o) = self.st.obj_mut(g) {
            o.set_u32(0x54, root);
        }
    }
    fn lookup_file(&mut self, name: &str) -> Option<u32> {
        let path = format!("{}Data\\{}", self.st.paths.exe_dir, name);
        if std::path::Path::new(&path).exists() {
            Some(self.st.alloc_obj(ObjKind::FileObject, 0x40))
        } else {
            None
        }
    }
    fn file_mark(&mut self, file: u32, on: bool) {
        if let Some(o) = self.st.obj_mut(file) {
            o.set_u8(0x10, on as u8);
        }
    }
    fn fallback_lookup(&mut self) -> Option<u32> {
        let path = format!("{}Data\\Fallout3.esm", self.st.paths.exe_dir);
        if std::path::Path::new(&path).exists() {
            Some(self.st.alloc_obj(ObjKind::FileObject, 0x40))
        } else {
            None
        }
    }
    fn fallback_mark(&mut self, file: u32, on: bool) {
        self.file_mark(file, on);
    }
    fn make_player(&mut self) -> u32 {
        let h = self.st.alloc_obj(ObjKind::Generic, 0x200);
        self.player = h;
        h
    }
    fn player_init(&mut self, player: u32, a: i32, b: i32) {
        if let Some(o) = self.st.obj_mut(player) {
            o.set_u32(0x60, a as u32);
            o.set_u32(0x64, b as u32);
        }
    }
    fn call_446220(&mut self, _v: i32) {
        self.call_va(0x00446220);
    }
    fn call_437990(&mut self) {
        self.call_va(0x00437990);
    }
    fn call_436770(&mut self) {
        self.call_va(0x00436770);
    }
    fn call_436980(&mut self) {
        self.call_va(0x00436980);
    }
    fn call_437b60(&mut self) {
        self.call_va(0x00437b60);
    }
    fn call_5b5ea0(&mut self) {
        self.call_va(0x005b5ea0);
    }
    fn lookup_npc(&mut self) -> u32 {
        // データ未読込の間は NPC 実体なし（0）を返す。読込後はデータ側が供給する。
        0
    }
    fn player_4e8670(&mut self, _npc: u32) {
        self.call_va(0x004e8670);
    }
    fn set_position(&mut self, x: f32, y: f32, z: f32) {
        let p = self.player;
        if let Some(o) = self.st.obj_mut(p) {
            o.set_f32(0x70, x);
            o.set_f32(0x74, y);
            o.set_f32(0x78, z);
        }
    }
    fn call_4e86c0(&mut self) {
        self.call_va(0x004e86c0);
    }
    fn player_refresh(&mut self) {
        self.call_va(0x00437990);
    }
    fn call_722110(&mut self, _v: i32) {
        self.call_va(0x00722110);
    }
    fn call_c24b70(&mut self, _npc: u32) {
        self.call_va(0x00c24b70);
    }
    fn call_43cd30(&mut self) {
        self.call_va(0x0043cd30);
    }
    fn set_rate_ms(&mut self, _v: f32) {
        self.call_va(0x0043c230);
    }
}

/// ワーカースレッドの登録簿（0x007facb0 の生成と 0x007f9d50 の待機の実体）。
static THREADS: Mutex<Option<HashMap<u32, std::thread::JoinHandle<()>>>> = Mutex::new(None);

/// ワーカースレッドを起動し、キーで登録する。スレッドの完了自体が
/// 完了信号であり、本体は状態へ触らない（待機側が印を書く）。
pub fn spawn_worker(key: u32) {
    let handle = std::thread::Builder::new()
        .name("fo3-worker".to_string())
        .spawn(move || {})
        .expect("ワーカースレッドの起動");
    let mut reg = THREADS.lock().expect("スレッド登録簿");
    reg.get_or_insert_with(HashMap::new).insert(key, handle);
}

/// 登録済みワーカーの終了を待つ（未登録なら即座に戻る）。
pub fn wait_worker(key: u32) {
    let handle = {
        let mut reg = THREADS.lock().expect("スレッド登録簿");
        reg.as_mut().and_then(|m| m.remove(&key))
    };
    if let Some(h) = handle {
        let _ = h.join();
    }
}

/// 既定手続きへ委ねる印（モデルへ渡す番兵値）。
pub const DEF_SENTINEL: i64 = i64::MIN + 0x5eed;

/// ウィンドウ手続きのバックエンド。OS からの呼出を受け、検証済み
/// モデル（0x006e5130）で分岐を決め、発生したイベントを実 OS・実状態へ
/// 実行する。戻り値 None は「既定手続きへ委ねる」を表す。
pub fn window_message(hwnd: usize, msg: u32, wparam: usize, lparam: isize) -> Option<i64> {
    use fo3_script::reatk_6e_b1b::m04::{window_proc, Ev};
    if msg == 0x0012 {
        // WM_QUIT: 終了要求を立てる。
        with_state(|st| st.quit_requested = true);
        return Some(0);
    }
    // 0x84（WM_NCHITTEST）は正典も先に既定手続きの結果を使う。
    let default_result = if msg == 0x84 {
        platform::def_window_proc(hwnd, msg, wparam, lparam) as i64
    } else {
        DEF_SENTINEL
    };
    let snap = with_state(|st| {
        let g = st.globals_obj;
        let flag_1d8 = st.obj(g).map(|o| o.u32_at(0x1d8) as i32).unwrap_or(0);
        (
            st.globals_obj != 0,
            st.running,
            st.cursor_visible,
            st.hwnd != 0,
            st.render_flag_word != 0,
            st.foreground,
            st.fullscreen,
            flag_1d8,
            hwnd == st.hwnd && st.hwnd != 0,
        )
    });
    let (gate_present, running, cursor_visible, os_present, renderer_present, foreground, fullscreen, flag_1d8, hwnd_is_target) = snap;
    let mut events: Vec<Ev> = Vec::new();
    let result = window_proc(
        msg, wparam, lparam,
        gate_present, running, cursor_visible, cursor_visible,
        None, os_present, renderer_present, None,
        foreground, fullscreen, 0, false, false, flag_1d8, false,
        os_present, !fullscreen, hwnd_is_target, false, wparam != 0,
        default_result, &mut events,
    );
    for ev in &events {
        match ev {
            Ev::CursorShow(show) => {
                platform::show_cursor(*show);
                with_state(|st| st.cursor_visible = *show);
            }
            Ev::Activate(active) => {
                with_state(|st| st.foreground = *active);
            }
            Ev::Destroyed => {
                with_state(|st| st.quit_requested = true);
            }
            Ev::SizeNotify(w, h) => {
                with_state(|st| {
                    let g = st.globals_obj;
                    if let Some(o) = st.obj_mut(g) {
                        o.set_u32(0x40, *w as u32);
                        o.set_u32(0x44, *h as u32);
                    }
                });
            }
            Ev::RendererReset => {
                with_state(|st| {
                    let g = st.globals_obj;
                    if let Some(o) = st.obj_mut(g) {
                        o.set_u8(0x48, 1);
                    }
                });
            }
            _ => {}
        }
    }
    if result == DEF_SENTINEL {
        None
    } else {
        Some(result)
    }
}
