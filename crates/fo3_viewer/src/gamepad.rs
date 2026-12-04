//! XInput ゲームパッドのポーリング (Phase 11c スコープ 5)。
//!
//! 原典 Fallout3.exe は XINPUT1_3.DLL の XInputGetState /
//! XInputSetState をインポートしてポーリングする (ポーリング側
//! FUN_00629b00 / FUN_006275f0、接続判定は戻り値 == ERROR_SUCCESS)。
//! 移植側も同じ DLL を実行時に解決して使い、DLL が無い環境や
//! パッド未接続時は None を返す。
//! 状態の解釈 (ボタン/軸マッピング、デッドゾーン 8689.0) は
//! fo3_ui::gamepad が担い、ここは OS 境界のアダプタに徹する。

#[cfg(windows)]
mod imp {
    use std::ffi::c_void;
    use std::sync::OnceLock;

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct XInputGamepad {
        buttons: u16,
        left_trigger: u8,
        right_trigger: u8,
        thumb_lx: i16,
        thumb_ly: i16,
        thumb_rx: i16,
        thumb_ry: i16,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct XInputState {
        packet_number: u32,
        gamepad: XInputGamepad,
    }

    #[repr(C)]
    #[derive(Clone, Copy, Default)]
    struct XInputVibration {
        left_motor: u16,
        right_motor: u16,
    }

    type GetStateFn = unsafe extern "system" fn(u32, *mut XInputState) -> u32;
    type SetStateFn = unsafe extern "system" fn(u32, *mut XInputVibration) -> u32;

    static FUNCS: OnceLock<Option<(GetStateFn, SetStateFn)>> = OnceLock::new();

    extern "system" {
        fn LoadLibraryW(name: *const u16) -> *mut c_void;
        fn GetProcAddress(module: *mut c_void, name: *const u8) -> *mut c_void;
    }

    fn funcs() -> Option<&'static (GetStateFn, SetStateFn)> {
        FUNCS
            .get_or_init(|| unsafe {
                let name: Vec<u16> = "xinput1_3.dll\0".encode_utf16().collect();
                let module = LoadLibraryW(name.as_ptr());
                if module.is_null() {
                    return None;
                }
                let get = GetProcAddress(module, b"XInputGetState\0".as_ptr());
                let set = GetProcAddress(module, b"XInputSetState\0".as_ptr());
                if get.is_null() || set.is_null() {
                    return None;
                }
                Some((
                    std::mem::transmute::<*mut c_void, GetStateFn>(get),
                    std::mem::transmute::<*mut c_void, SetStateFn>(set),
                ))
            })
            .as_ref()
    }

    /// ユーザー 0 のパッド状態を取得する。未接続なら None。
    pub fn poll() -> Option<fo3_ui::gamepad::XInputStateRaw> {
        let (get_state, _) = funcs()?;
        let mut state = XInputState::default();
        // ERROR_SUCCESS (0) のときだけ接続中 (原典 FUN_00629b00 と同じ判定)
        if unsafe { get_state(0, &mut state) } != 0 {
            return None;
        }
        let g = state.gamepad;
        Some(fo3_ui::gamepad::XInputStateRaw {
            buttons: g.buttons,
            left_trigger: g.left_trigger,
            right_trigger: g.right_trigger,
            thumb_lx: g.thumb_lx,
            thumb_ly: g.thumb_ly,
            thumb_rx: g.thumb_rx,
            thumb_ry: g.thumb_ry,
        })
    }

    /// ランブルを設定する (呼び出し側で INI bGamePadRumble を確認すること)。
    pub fn set_rumble(rumble: fo3_ui::gamepad::Rumble) {
        if let Some((_, set_state)) = funcs() {
            let mut vib = XInputVibration {
                left_motor: rumble.left_motor,
                right_motor: rumble.right_motor,
            };
            unsafe {
                let _ = set_state(0, &mut vib);
            }
        }
    }
}

#[cfg(not(windows))]
mod imp {
    /// 非 Windows では XInput は存在しないため常に未接続。
    pub fn poll() -> Option<fo3_ui::gamepad::XInputStateRaw> {
        None
    }

    pub fn set_rumble(_rumble: fo3_ui::gamepad::Rumble) {}
}

pub use imp::{poll, set_rumble};
