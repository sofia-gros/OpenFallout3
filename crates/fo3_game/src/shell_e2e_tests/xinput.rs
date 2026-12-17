//! X11 XTEST による実入力注入 (Xvfb 前提)。
//!
//! winit の `KeyEvent` は外部から構築できない (非公開
//! フィールドを持つ) ため、合成 `WindowEvent` では本番の
//! キー経路を駆動できない。本モジュールは X サーバへ別
//! クライアントとして接続し、ゲームの実ウィンドウへ
//! XTEST の偽入力 (物理デバイス相当) を送る。イベントは
//! 実イベントループ → winit → 殻の入力振り分けという
//! 実機と同一の経路を通る。
//!
//! キーコードは Xvfb の既定キーマップ (evdev) の X
//! キーコード (evdev スキャンコード + 8)。

use winit::keyboard::KeyCode;
use x11rb::connection::Connection;
use x11rb::protocol::xproto::{AtomEnum, ConnectionExt as _, InputFocus};
use x11rb::protocol::xtest::ConnectionExt as _;
use x11rb::rust_connection::RustConnection;

/// XTEST イベント種別 (X.h の定数)。
const KEY_PRESS: u8 = 2;
const KEY_RELEASE: u8 = 3;
const BUTTON_PRESS: u8 = 4;
const BUTTON_RELEASE: u8 = 5;
const MOTION_NOTIFY: u8 = 6;

/// 左 Shift の X キーコード (evdev)。
const KEYCODE_SHIFT_L: u8 = 50;

/// winit の `KeyCode` から X キーコード (evdev 配列) へ。
fn keycode(code: KeyCode) -> Option<u8> {
    Some(match code {
        KeyCode::Escape => 9,
        KeyCode::Digit1 => 10,
        KeyCode::Digit2 => 11,
        KeyCode::Digit3 => 12,
        KeyCode::Digit4 => 13,
        KeyCode::KeyQ => 24,
        KeyCode::KeyW => 25,
        KeyCode::KeyE => 26,
        KeyCode::KeyR => 27,
        KeyCode::KeyT => 28,
        KeyCode::KeyY => 29,
        KeyCode::KeyU => 30,
        KeyCode::KeyI => 31,
        KeyCode::KeyO => 32,
        KeyCode::KeyP => 33,
        KeyCode::Backspace => 22,
        KeyCode::Enter => 36,
        KeyCode::KeyA => 38,
        KeyCode::KeyS => 39,
        KeyCode::KeyD => 40,
        KeyCode::KeyF => 41,
        KeyCode::KeyG => 42,
        KeyCode::KeyH => 43,
        KeyCode::KeyJ => 44,
        KeyCode::KeyK => 45,
        KeyCode::KeyL => 46,
        KeyCode::Semicolon => 47,
        KeyCode::KeyZ => 52,
        KeyCode::KeyX => 53,
        KeyCode::KeyC => 54,
        KeyCode::KeyV => 55,
        KeyCode::KeyB => 56,
        KeyCode::KeyN => 57,
        KeyCode::KeyM => 58,
        KeyCode::Space => 65,
        KeyCode::NumpadEnter => 104,
        KeyCode::ArrowLeft => 113,
        KeyCode::ArrowUp => 111,
        KeyCode::ArrowRight => 114,
        KeyCode::ArrowDown => 116,
        KeyCode::ShiftLeft => KEYCODE_SHIFT_L,
        _ => return None,
    })
}

/// 文字から (キーコード, Shift 要否) へ。
fn char_keycode(c: char) -> Option<(u8, bool)> {
    let upper = c.is_ascii_uppercase();
    let code = match c.to_ascii_lowercase() {
        'q' => 24,
        'w' => 25,
        'e' => 26,
        'r' => 27,
        't' => 28,
        'y' => 29,
        'u' => 30,
        'i' => 31,
        'o' => 32,
        'p' => 33,
        'a' => 38,
        's' => 39,
        'd' => 40,
        'f' => 41,
        'g' => 42,
        'h' => 43,
        'j' => 44,
        'k' => 45,
        'l' => 46,
        'z' => 52,
        'x' => 53,
        'c' => 54,
        'v' => 55,
        'b' => 56,
        'n' => 57,
        'm' => 58,
        ' ' => 65,
        _ => return None,
    };
    Some((code, upper))
}

/// ゲームウィンドウへの入力注入器。
pub struct XInjector {
    conn: RustConnection,
    root: u32,
    window: u32,
}

impl XInjector {
    /// 接続し、タイトルに "OpenFallout3" を含むウィンドウを
    /// 探してフォーカスする。見つからなければ None。
    pub fn acquire() -> Option<Self> {
        let (conn, screen_num) = x11rb::connect(None).ok()?;
        let root = conn.setup().roots[screen_num].root;
        let tree = conn.query_tree(root).ok()?.reply().ok()?;
        let name_atom = conn
            .intern_atom(false, b"_NET_WM_NAME")
            .ok()?
            .reply()
            .ok()?
            .atom;
        let mut found = None;
        for child in tree.children {
            // _NET_WM_NAME (UTF8) と WM_NAME の両方を見る。
            for atom in [name_atom, u32::from(AtomEnum::WM_NAME)] {
                if let Ok(cookie) = conn.get_property(false, child, atom, AtomEnum::ANY, 0, 64) {
                    if let Ok(prop) = cookie.reply() {
                        if let Ok(title) = std::str::from_utf8(&prop.value) {
                            if title.contains("OpenFallout3") {
                                found = Some(child);
                            }
                        }
                    }
                }
            }
            if found.is_some() {
                break;
            }
        }
        let window = found?;
        let inj = Self {
            conn,
            root,
            window,
        };
        inj.focus();
        Some(inj)
    }

    /// ゲームウィンドウへ入力フォーカスを移す。
    pub fn focus(&self) {
        let _ = self
            .conn
            .set_input_focus(InputFocus::PARENT, self.window, 0u32);
        let _ = self.conn.flush();
    }

    /// 偽入力イベントを 1 件送る。
    fn fake(&self, type_: u8, detail: u8, root_x: i16, root_y: i16) {
        let _ = self
            .conn
            .xtest_fake_input(type_, detail, 0u32, self.root, root_x, root_y, 0);
    }

    /// キーの押下/解放。
    pub fn key(&self, code: KeyCode, pressed: bool) {
        let Some(kc) = keycode(code) else { return };
        self.fake(if pressed { KEY_PRESS } else { KEY_RELEASE }, kc, 0, 0);
        let _ = self.conn.flush();
    }

    /// キーのタップ (押下→解放)。
    pub fn tap(&self, code: KeyCode) {
        self.key(code, true);
        self.key(code, false);
    }

    /// 文字列をタイプする (Shift の要る文字は Shift を併用)。
    pub fn type_text(&self, text: &str) {
        for c in text.chars() {
            let Some((kc, shift)) = char_keycode(c) else {
                continue;
            };
            if shift {
                self.fake(KEY_PRESS, KEYCODE_SHIFT_L, 0, 0);
            }
            self.fake(KEY_PRESS, kc, 0, 0);
            self.fake(KEY_RELEASE, kc, 0, 0);
            if shift {
                self.fake(KEY_RELEASE, KEYCODE_SHIFT_L, 0, 0);
            }
        }
        let _ = self.conn.flush();
    }

    /// ポインタの相対移動 (視点回転用)。XTEST の motion は
    /// detail=1 で相対移動になる。
    pub fn motion_relative(&self, dx: i16, dy: i16) {
        self.fake(MOTION_NOTIFY, 1, dx, dy);
        let _ = self.conn.flush();
    }

    /// ゲームウィンドウのルート座標原点 (左上)。
    pub fn window_origin(&self) -> Option<(i32, i32)> {
        use x11rb::protocol::xproto::ConnectionExt as _;
        let tr = self
            .conn
            .translate_coordinates(self.window, self.root, 0, 0)
            .ok()?
            .reply()
            .ok()?;
        Some((tr.dst_x as i32, tr.dst_y as i32))
    }

    /// ポインタの絶対移動 (ルート座標)。XTEST の motion は
    /// detail=0 で絶対移動になる。
    pub fn motion_absolute(&self, root_x: i16, root_y: i16) {
        self.fake(MOTION_NOTIFY, 0, root_x, root_y);
        let _ = self.conn.flush();
    }

    /// マウスボタンの押下/解放 (1 = 左)。
    pub fn button(&self, button: u8, pressed: bool) {
        self.fake(
            if pressed { BUTTON_PRESS } else { BUTTON_RELEASE },
            button,
            0,
            0,
        );
        let _ = self.conn.flush();
    }
}
