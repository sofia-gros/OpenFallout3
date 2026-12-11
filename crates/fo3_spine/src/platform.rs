//! プラットフォーム層: 正典が用いる OS 呼び出し（ミューテックス・
//! ウィンドウ・メッセージ・シェルフォルダ・レジストリ）を実物で提供する。
//! Windows では Win32 API を直接呼び、それ以外ではコンパイルと検証が
//! 通る範囲の等価な代替（標準ライブラリ）を返す。文字列定数
//! （"Fallout3GameMutex"・"Fallout3" 等）は実 exe から実測した正典の値。

/// ゲームのミューテックス名（実 exe の文字列定数）。
pub const MUTEX_NAME: &str = "Fallout3GameMutex";
/// ウィンドウクラス名（実 exe の文字列定数）。
pub const CLASS_NAME: &str = "Fallout3";
/// 既定 INI 名（実 exe の文字列定数）。
pub const INI_NAME: &str = "FALLOUT.INI";
/// 嗜好 INI 名（実 exe の文字列定数）。
pub const PREFS_NAME: &str = "FalloutPrefs.ini";
/// ランチャー実行ファイル名（実 exe の文字列定数）。
pub const LAUNCHER_NAME: &str = "FalloutLauncher.exe";
/// 既起動時のメッセージ本文（実 exe 0x00e11488 の文字列定数）。
pub const MSG_ALREADY_RUNNING: &str = "There is already an instance of Fallout 3 running";
/// リモートセッション拒否のメッセージ本文（実 exe 0x00e11454 の文字列定数）。
pub const MSG_REMOTE_SESSION: &str = "This application cannot be run from remote desktop.";
/// メッセージボックスのキャプション（実 exe 0x00de72a0 の文字列定数）。
pub const MSG_CAPTION: &str = "Error";

/// 取り出したメッセージ1件（PeekMessage の写し）。
#[derive(Clone, Copy)]
pub struct RawMsg {
    /// 対象ウィンドウ。
    pub hwnd: usize,
    /// メッセージ番号。
    pub msg: u32,
    /// WPARAM。
    pub wparam: usize,
    /// LPARAM。
    pub lparam: isize,
}

#[cfg(windows)]
mod win {
    use super::RawMsg;

    type WndProc = unsafe extern "system" fn(usize, u32, usize, isize) -> isize;

    #[repr(C)]
    struct WndClassExA {
        cb_size: u32,
        style: u32,
        lpfn_wnd_proc: WndProc,
        cb_cls_extra: i32,
        cb_wnd_extra: i32,
        h_instance: usize,
        h_icon: usize,
        h_cursor: usize,
        hbr_background: usize,
        lpsz_menu_name: usize,
        lpsz_class_name: usize,
        h_icon_sm: usize,
    }

    #[repr(C)]
    #[derive(Clone, Copy)]
    struct Msg {
        hwnd: usize,
        message: u32,
        wparam: usize,
        lparam: isize,
        time: u32,
        pt_x: i32,
        pt_y: i32,
        l_private: u32,
    }

    #[repr(C)]
    struct SystemInfo {
        arch: u16,
        reserved: u16,
        page_size: u32,
        min_addr: usize,
        max_addr: usize,
        active_mask: usize,
        num_processors: u32,
        proc_type: u32,
        alloc_granularity: u32,
        proc_level: u16,
        proc_revision: u16,
    }

    extern "system" {
        fn GetModuleHandleA(name: usize) -> usize;
        fn GetAsyncKeyState(vk: i32) -> i16;
        fn CreateMutexA(attrs: usize, initial: i32, name: *const u8) -> usize;
        fn GetLastError() -> u32;
        fn GetSystemMetrics(index: i32) -> i32;
        fn GetSystemInfo(info: *mut SystemInfo);
        fn FindWindowA(class_name: *const u8, window_name: usize) -> usize;
        fn SetForegroundWindow(hwnd: usize) -> i32;
        fn MessageBoxA(hwnd: usize, text: *const u8, caption: *const u8, kind: u32) -> i32;
        fn RegisterClassExA(cls: *const WndClassExA) -> u16;
        fn CreateWindowExA(
            ex_style: u32, class_name: *const u8, window_name: *const u8, style: u32,
            x: i32, y: i32, w: i32, h: i32, parent: usize, menu: usize,
            instance: usize, param: usize,
        ) -> usize;
        fn PeekMessageA(msg: *mut Msg, hwnd: usize, min: u32, max: u32, remove: u32) -> i32;
        fn TranslateMessage(msg: *const Msg) -> i32;
        fn DispatchMessageA(msg: *const Msg) -> isize;
        fn DefWindowProcA(hwnd: usize, msg: u32, w: usize, l: isize) -> isize;
        fn ShowCursor(show: i32) -> i32;
        fn Sleep(ms: u32);
        fn GetTickCount() -> u32;
        fn GetCurrentThreadId() -> u32;
        fn ShellExecuteA(
            hwnd: usize, op: *const u8, file: *const u8, params: usize,
            dir: usize, show: i32,
        ) -> usize;
        fn SHGetFolderPathA(hwnd: usize, csidl: i32, token: usize, flags: u32, path: *mut u8) -> i32;
        fn RegOpenKeyExA(hkey: isize, sub: *const u8, opts: u32, sam: u32, out: *mut isize) -> i32;
        fn RegCloseKey(hkey: isize) -> i32;
    }

    fn cstr(s: &str) -> Vec<u8> {
        let mut v = s.as_bytes().to_vec();
        v.push(0);
        v
    }

    /// 自プロセスのモジュールハンドル。
    pub fn module_handle() -> usize {
        unsafe { GetModuleHandleA(0) }
    }

    /// 仮想キーが押されているか。
    pub fn key_down(vk: i32) -> bool {
        unsafe { GetAsyncKeyState(vk) & -32768 != 0 }
    }

    /// ゲームミューテックスを作り、既存（ERROR_ALREADY_EXISTS）なら true。
    pub fn create_mutex() -> bool {
        let name = cstr(super::MUTEX_NAME);
        unsafe {
            let _h = CreateMutexA(0, 0, name.as_ptr());
            GetLastError() == 183
        }
    }

    /// リモートセッションかどうか。
    pub fn is_remote_session() -> bool {
        unsafe { GetSystemMetrics(0x1000) != 0 }
    }

    /// プロセッサ数。
    pub fn processor_count() -> u32 {
        unsafe {
            let mut info = SystemInfo {
                arch: 0, reserved: 0, page_size: 0, min_addr: 0, max_addr: 0,
                active_mask: 0, num_processors: 1, proc_type: 0,
                alloc_granularity: 0, proc_level: 0, proc_revision: 0,
            };
            GetSystemInfo(&mut info);
            info.num_processors.max(1)
        }
    }

    /// 既存のゲームウィンドウを探す（無ければ 0）。
    pub fn find_window() -> usize {
        let cls = cstr(super::CLASS_NAME);
        unsafe { FindWindowA(cls.as_ptr(), 0) }
    }

    /// ウィンドウを前面へ出す。
    pub fn set_foreground(hwnd: usize) {
        unsafe {
            SetForegroundWindow(hwnd);
        }
    }

    /// メッセージボックスを表示する。
    pub fn message_box(text: &str, caption: &str) {
        let t = cstr(text);
        let c = cstr(caption);
        unsafe {
            MessageBoxA(0, t.as_ptr(), c.as_ptr(), 0);
        }
    }

    /// ウィンドウクラスを登録する（手続きは背骨側の実手続き）。
    pub fn register_class(hinstance: usize, proc_: WndProc) -> bool {
        let cls_name = cstr(super::CLASS_NAME);
        let cls = WndClassExA {
            cb_size: std::mem::size_of::<WndClassExA>() as u32,
            style: 0x0003, // CS_HREDRAW | CS_VREDRAW
            lpfn_wnd_proc: proc_,
            cb_cls_extra: 0,
            cb_wnd_extra: 0,
            h_instance: hinstance,
            h_icon: 0,
            h_cursor: 0,
            hbr_background: 0,
            lpsz_menu_name: 0,
            lpsz_class_name: cls_name.as_ptr() as usize,
            h_icon_sm: 0,
        };
        unsafe { RegisterClassExA(&cls) != 0 }
    }

    /// 主ウィンドウを作る（失敗時は 0）。
    pub fn create_window(hinstance: usize, w: i32, h: i32) -> usize {
        let cls = cstr(super::CLASS_NAME);
        let title = cstr("Fallout 3");
        unsafe {
            CreateWindowExA(
                0, cls.as_ptr(), title.as_ptr(), 0x00cf0000, // WS_OVERLAPPEDWINDOW
                0x80000000u32 as i32, 0x80000000u32 as i32, w, h, 0, 0, hinstance, 0,
            )
        }
    }

    /// メッセージを1件取り出す（無ければ None）。
    pub fn peek_message() -> Option<RawMsg> {
        unsafe {
            let mut m = Msg { hwnd: 0, message: 0, wparam: 0, lparam: 0, time: 0, pt_x: 0, pt_y: 0, l_private: 0 };
            if PeekMessageA(&mut m, 0, 0, 0, 1) != 0 {
                let raw = RawMsg { hwnd: m.hwnd, msg: m.message, wparam: m.wparam, lparam: m.lparam };
                TranslateMessage(&m);
                DispatchMessageA(&m);
                Some(raw)
            } else {
                None
            }
        }
    }

    /// 既定ウィンドウ手続きへ委ねる。
    pub fn def_window_proc(hwnd: usize, msg: u32, w: usize, l: isize) -> isize {
        unsafe { DefWindowProcA(hwnd, msg, w, l) }
    }

    /// カーソル表示を切り替える。
    pub fn show_cursor(show: bool) -> i32 {
        unsafe { ShowCursor(if show { 1 } else { 0 }) }
    }

    /// ミリ秒スリープ。
    pub fn sleep_ms(ms: u32) {
        unsafe { Sleep(ms) }
    }

    /// 起動後ミリ秒。
    pub fn tick_count() -> u32 {
        unsafe { GetTickCount() }
    }

    /// 現在スレッド ID。
    pub fn current_thread_id() -> u32 {
        unsafe { GetCurrentThreadId() }
    }

    /// シェル実行（戻り値 >32 で成功）。ランチャー起動に用いる。
    pub fn shell_execute(file: &str) -> bool {
        let op = cstr("open");
        let f = cstr(file);
        unsafe { ShellExecuteA(0, op.as_ptr(), f.as_ptr(), 0, 0, 1) > 32 }
    }

    /// シェルフォルダ（CSIDL）を実パスで返す。
    pub fn shell_folder(csidl: i32) -> Option<String> {
        let mut buf = vec![0u8; 260];
        let rc = unsafe { SHGetFolderPathA(0, csidl, 0, 0, buf.as_mut_ptr()) };
        if rc != 0 {
            return None;
        }
        let end = buf.iter().position(|&b| b == 0).unwrap_or(buf.len());
        Some(String::from_utf8_lossy(&buf[..end]).into_owned())
    }

    /// レジストリに Bethesda の Fallout3 キーが存在するか。
    pub fn registry_game_key_exists() -> bool {
        let sub = cstr("Software\\Bethesda Softworks\\Fallout3");
        let mut hkey: isize = 0;
        let rc = unsafe { RegOpenKeyExA(-2147483646, sub.as_ptr(), 0, 0x20019, &mut hkey) };
        if rc == 0 {
            unsafe { RegCloseKey(hkey) };
            true
        } else {
            false
        }
    }
}

#[cfg(not(windows))]
mod win {
    use super::RawMsg;

    pub type WndProc = unsafe extern "system" fn(usize, u32, usize, isize) -> isize;

    /// 非 Windows ではモジュールハンドル 0。
    pub fn module_handle() -> usize { 0 }
    /// 非 Windows ではキー入力なし。
    pub fn key_down(_vk: i32) -> bool { false }
    /// 非 Windows では既存ミューテックスなしとして扱う。
    pub fn create_mutex() -> bool { false }
    /// 非 Windows ではリモートセッションなし。
    pub fn is_remote_session() -> bool { false }
    /// 並列度からプロセッサ数を得る。
    pub fn processor_count() -> u32 {
        std::thread::available_parallelism().map(|n| n.get() as u32).unwrap_or(1)
    }
    /// 非 Windows では既存ウィンドウなし。
    pub fn find_window() -> usize { 0 }
    /// 非 Windows では何もしない。
    pub fn set_foreground(_hwnd: usize) {}
    /// 非 Windows では標準出力へ出す。
    pub fn message_box(text: &str, caption: &str) {
        eprintln!("{}: {}", caption, text);
    }
    /// 非 Windows では登録成功として扱う。
    pub fn register_class(_h: usize, _p: WndProc) -> bool { true }
    /// 非 Windows ではウィンドウを作らない（ハンドル 0）。
    pub fn create_window(_h: usize, _w: i32, _hgt: i32) -> usize { 0 }
    /// 非 Windows ではメッセージなし。
    pub fn peek_message() -> Option<RawMsg> { None }
    /// 非 Windows では既定結果 0。
    pub fn def_window_proc(_hwnd: usize, _msg: u32, _w: usize, _l: isize) -> isize { 0 }
    /// 非 Windows では表示カウンタ 0。
    pub fn show_cursor(_show: bool) -> i32 { 0 }
    /// 標準スリープ。
    pub fn sleep_ms(ms: u32) {
        std::thread::sleep(std::time::Duration::from_millis(ms as u64));
    }
    /// 単調時計のミリ秒（下位 32bit）。
    pub fn tick_count() -> u32 {
        use std::time::{SystemTime, UNIX_EPOCH};
        SystemTime::now().duration_since(UNIX_EPOCH).map(|d| d.as_millis() as u32).unwrap_or(0)
    }
    /// 非 Windows ではスレッド ID の代替として 1。
    pub fn current_thread_id() -> u32 { 1 }
    /// 非 Windows ではシェル実行を行わない。
    pub fn shell_execute(_file: &str) -> bool { false }
    /// 非 Windows では HOME を返す。
    pub fn shell_folder(_csidl: i32) -> Option<String> {
        std::env::var("HOME").ok()
    }
    /// 非 Windows ではレジストリなし。
    pub fn registry_game_key_exists() -> bool { false }
}

pub use win::*;

/// ゲームのウィンドウクラスを背骨の実手続きで登録する。
#[cfg(windows)]
pub fn register_game_class(hinstance: usize) -> bool {
    register_class(hinstance, game_wnd_proc)
}

/// 非 Windows では登録成功として扱う（検証専用経路）。
#[cfg(not(windows))]
pub fn register_game_class(_hinstance: usize) -> bool {
    true
}

/// 背骨のウィンドウ手続き本体（OS から呼ばれる実手続き）。
/// 処理は backends のウィンドウ手続きバックエンドへ委ね、委ね先が
/// 既定処理を指示した場合は DefWindowProc へ回す。
#[cfg(windows)]
pub unsafe extern "system" fn game_wnd_proc(hwnd: usize, msg: u32, w: usize, l: isize) -> isize {
    match crate::backends::window_message(hwnd, msg, w, l) {
        Some(v) => v as isize,
        None => def_window_proc(hwnd, msg, w, l),
    }
}
