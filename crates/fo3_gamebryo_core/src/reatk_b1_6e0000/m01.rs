//! 第一群その1: イベント送信の共通形とポインタペイロード群。
//! 未同定の呼び先・大域フラグは seam（引数・クロージャ）として受け取る。
//! イベントは タグ＋32ビットワード4個のペイロードで表す（ポインタは識別子値）。

/// 送信イベント（タグ＋ペイロード4ワード）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Event {
    pub tag: i32,
    pub words: [u32; 4],
}

impl Event {
    pub fn new(tag: i32) -> Self {
        Event { tag, words: [0; 4] }
    }
}

/// 送信分岐の共通トレース: キューモードなら送信し、失敗でブレーク処理を呼ぶ。
/// キューモードでなければ直接処理へ渡す。
pub fn dispatch(
    queue_mode: bool,
    event: &Event,
    submit: &mut dyn FnMut(&Event) -> bool,
    on_break: &mut dyn FnMut(),
    direct: &mut dyn FnMut(&Event),
) {
    if queue_mode {
        if !submit(event) {
            on_break();
        }
    } else {
        direct(event);
    }
}

/// ポインタ1個のペイロードでイベントを作る。
fn pointer_event(tag: i32, id: u32) -> Event {
    let mut e = Event::new(tag);
    e.words[0] = id;
    e
}

/// 0x006f2d20: タグ0x29、ポインタ1個を送信する。
pub fn submit_pointer_29(id: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    dispatch(queue_mode, &pointer_event(0x29, id), submit, on_break, direct);
}

/// 0x006f2fa0: タグ0x17、ポインタ1個を送信する。
pub fn submit_pointer_17(id: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    dispatch(queue_mode, &pointer_event(0x17, id), submit, on_break, direct);
}

/// 0x006f31a0: タグ0x1b、ポインタ1個を送信する。
pub fn submit_pointer_1b(id: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    dispatch(queue_mode, &pointer_event(0x1b, id), submit, on_break, direct);
}

/// 0x006f3210: タグ0x1c、ポインタ1個を送信する。
pub fn submit_pointer_1c(id: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    dispatch(queue_mode, &pointer_event(0x1c, id), submit, on_break, direct);
}

/// 0x006f3280: タグ0x1d、ポインタ1個を送信する。
pub fn submit_pointer_1d(id: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    dispatch(queue_mode, &pointer_event(0x1d, id), submit, on_break, direct);
}

/// 0x006f3610: タグ0x27、ポインタ1個を送信する。
pub fn submit_pointer_27(id: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    dispatch(queue_mode, &pointer_event(0x27, id), submit, on_break, direct);
}

/// 0x006f3680: タグ0x28、ポインタ1個を送信する。
pub fn submit_pointer_28(id: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    dispatch(queue_mode, &pointer_event(0x28, id), submit, on_break, direct);
}

/// 0x006f36f0: タグ0x2e、ポインタ1個を送信する。
pub fn submit_pointer_2e(id: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    dispatch(queue_mode, &pointer_event(0x2e, id), submit, on_break, direct);
}
