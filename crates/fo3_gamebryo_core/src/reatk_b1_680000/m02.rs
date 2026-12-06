//! 第一群その2: 選択解除・コントローライベント・設定適用・フェード等の本体群。

/// 0x006805f0: メニューが存在すれば選択を 0 で解除し、コード 0x20 を通知する。
pub fn clear_selection(present: bool, clear: &mut dyn FnMut(u32), notify: &mut dyn FnMut(u32)) {
    if present {
        clear(0);
        notify(0x20);
    }
}

/// 0x0068ce20: 特殊イベント 0x80000008 はタイル応答時のみ処理し、
/// それ以外はコントローラ準備完了時に転送＋再描画する。
pub fn controller_event(
    event: u32,
    tile_has: &mut dyn FnMut(u32) -> bool,
    invoke: &mut dyn FnMut(u32),
    ready: &mut dyn FnMut() -> bool,
    forward: &mut dyn FnMut(u32),
    refresh: &mut dyn FnMut(),
) -> bool {
    if event == 0x8000_0008 {
        if tile_has(0xfaf) {
            invoke(1);
            return true;
        }
        return false;
    }
    if ready() {
        forward(event);
        refresh();
        return true;
    }
    false
}

/// 設定適用対象の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SettingState {
    pub current: f32,
    pub settings: [f32; 4],
    pub time: f32,
}

/// 0x00697500: 現在値と異なる設定を選んだときだけ値を差し替え、時刻を記録し、
/// 音響有効かつ再生指定なら音を鳴らす。
pub fn apply_setting(
    state: &mut SettingState,
    index: usize,
    play: bool,
    now: f32,
    sound_enabled: bool,
    play_sound: &mut dyn FnMut(),
) {
    if state.current != state.settings[index] {
        state.current = state.settings[index];
        state.time = now;
        if sound_enabled && play {
            play_sound();
        }
    }
}

/// フェード対象の状態。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FadeState {
    pub enabled: bool,
    pub start: f32,
    pub progress: f32,
    pub duration: f32,
    pub next: f32,
}

/// 0x00699730: 経過割合を記録し、閾値を超えたら無効化して次回時刻を乱数 seam で決める。
/// 閾値は正典の2定数の和を seam として受け取る。
pub fn update_fade(
    state: &mut FadeState,
    value: f32,
    threshold_sum: f64,
    modulus: u32,
    random: &mut dyn FnMut() -> i32,
) {
    let mut elapsed = value - state.start;
    elapsed /= state.duration;
    state.progress = elapsed;
    if (elapsed as f64) > threshold_sum {
        state.enabled = false;
        state.next = (random() as i64 % modulus as i64) as f32 + value;
    }
}

/// 0x006808d0: 対象が存在しフラグ bit0 が無ければ表示更新＋内部更新を行い、
/// それ以外はフォールバックへコード 1 を渡す。
pub fn display_or_fallback(
    present: bool,
    flags: i32,
    show: &mut dyn FnMut(),
    update: &mut dyn FnMut(i32, i32),
    fallback: &mut dyn FnMut(i32),
) {
    if present && (flags & 1) == 0 {
        show();
        update(256, 0);
    } else {
        fallback(1);
    }
}

/// 0x0068cbb0: メンバ文字列をテキストへ設定し、コールバックがあれば
/// その戻り値を数値タイルへ設定する。
pub fn refresh_member_display(
    set_text: &mut dyn FnMut(u32),
    member_text: &mut dyn FnMut(i32) -> u32,
    callback: Option<&mut dyn FnMut(u32) -> u8>,
    callback_arg: &mut dyn FnMut() -> u32,
    set_number: &mut dyn FnMut(f32),
) {
    set_text(member_text(1));
    if let Some(cb) = callback {
        let value = cb(callback_arg());
        set_number(value as f32);
    }
}

/// 0x0069ba10: 4つの対象について、選択位置以外を隠し、選択位置を表示する。
pub fn set_hidden_group(flags: &mut [Option<u32>; 4], index: usize) {
    for (i, slot) in flags.iter_mut().enumerate() {
        if let Some(word) = slot {
            if i != index {
                *word |= 1;
            } else {
                *word &= !1u32;
            }
        }
    }
}

/// 0x0069feb0: ゲートが開いていて有効なときだけ、代替／通常のどちらかへ引数を渡す。
pub fn dispatch_alternate(
    blocked: bool,
    enabled: bool,
    alternate: bool,
    args: (u32, u32, u32, u32),
    call_alt: &mut dyn FnMut((u32, u32, u32, u32)),
    call_main: &mut dyn FnMut((u32, u32, u32, u32)),
) {
    if !blocked && enabled {
        if alternate {
            call_alt(args);
        } else {
            call_main(args);
        }
    }
}
