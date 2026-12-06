//! 第一群その2: 値ペイロードのイベント送信と、参照カウント付きオブジェクト送信。
use crate::reatk_b1_6e0000::m01::{dispatch, Event};

/// 0x006f3470: タグ0x24、浮動小数4個（値＋3成分）を送信する。
/// 原典はキューモード分岐の末尾で早期復帰するが、その後に処理はないため観測トレースは共通形と同一。
pub fn submit_float4_24(value: f32, vec: [f32; 3], queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    let mut e = Event::new(0x24);
    e.words = [value.to_bits(), vec[0].to_bits(), vec[1].to_bits(), vec[2].to_bits()];
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 0x006f3500: タグ0x25、浮動小数4個（値＋3成分）を送信する。
pub fn submit_float4_25(value: f32, vec: [f32; 3], queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    let mut e = Event::new(0x25);
    e.words = [value.to_bits(), vec[0].to_bits(), vec[1].to_bits(), vec[2].to_bits()];
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 0x006f2f20: タグ0x16、整数2個を送信する。
pub fn submit_pair_16(first: i32, second: i32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    let mut e = Event::new(0x16);
    e.words[0] = first as u32;
    e.words[1] = second as u32;
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 0x006f30a0: タグ0x19、整数2個＋浮動小数1個を送信する。
pub fn submit_mixed_19(first: i32, second: i32, third: f32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    let mut e = Event::new(0x19);
    e.words[0] = first as u32;
    e.words[1] = second as u32;
    e.words[2] = third.to_bits();
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 0x006f21a0: タグ0x20、符号なし整数2個を送信する。
pub fn submit_pair_u32_20(first: u32, second: u32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    let mut e = Event::new(0x20);
    e.words[0] = first;
    e.words[1] = second;
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 0x006f3400: タグ0x23、ポインタ＋文字（ペイロードオフセット4）を送信する。
pub fn submit_pointer_flag_23(id: u32, flag: u8, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    let mut e = Event::new(0x23);
    e.words[0] = id;
    e.words[1] = flag as u32;
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 0x006f32f0: タグ0x1e、ポインタ＋文字2個（ペイロードオフセット4と8）を送信する。
pub fn submit_pointer_flags_1e(id: u32, first: u8, second: u8, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    let mut e = Event::new(0x1e);
    e.words[0] = id;
    e.words[1] = first as u32;
    e.words[2] = second as u32;
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 0x006f2810: タグ0x0d、対象ポインタ＋値＋フラグを送信する。対象が無い場合は何もしない。
pub fn submit_target_value_flag_0d(target: u32, value: f32, flag: u8, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    if target == 0 {
        return;
    }
    let mut e = Event::new(0x0d);
    e.words[0] = target;
    e.words[1] = value.to_bits();
    e.words[2] = flag as u32;
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 0x006f29a0: タグ0x0f、対象ポインタ＋文字2個を送信する。対象が無い場合は何もしない。
/// 原典の送信先は第2スロットだが、送信分岐のトレースは共通形と同一。
pub fn submit_target_chars_0f(target: u32, first: u8, second: u8, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    if target == 0 {
        return;
    }
    let mut e = Event::new(0x0f);
    e.words[0] = target;
    e.words[1] = first as u32;
    e.words[2] = second as u32;
    dispatch(queue_mode, &e, submit, on_break, direct);
}

/// 参照カウント付きオブジェクトの最小表現。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefObj {
    pub id: u32,
    pub refs: i32,
}

/// 0x006f24d0: タグ9、オブジェクト＋パラメータを送信する。
/// 送信前に参照カウントを増やす。オブジェクトが無い場合は何もしない。
pub fn post_object_09(object: Option<&mut RefObj>, param: i32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    if let Some(obj) = object {
        let mut e = Event::new(9);
        e.words[0] = obj.id;
        e.words[1] = param as u32;
        obj.refs = obj.refs.wrapping_add(1);
        dispatch(queue_mode, &e, submit, on_break, direct);
    }
}

/// 0x006f2560: タグ10、オブジェクトだけを送信する。
/// 送信前に参照カウントを増やす。オブジェクトが無い場合は何もしない。
pub fn post_object_0a(object: Option<&mut RefObj>, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    if let Some(obj) = object {
        let mut e = Event::new(10);
        e.words[0] = obj.id;
        obj.refs = obj.refs.wrapping_add(1);
        dispatch(queue_mode, &e, submit, on_break, direct);
    }
}

/// 0x006f2680: タグ0x11、コード＋オブジェクトを送信する。
/// メッセージ配置は ワード0=コード、ワード1=オブジェクト。
/// 送信前に参照カウントを増やす。オブジェクトが無い場合は何もしない。
pub fn post_object_code_11(object: Option<&mut RefObj>, code: i32, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    if let Some(obj) = object {
        let mut e = Event::new(0x11);
        e.words[0] = code as u32;
        e.words[1] = obj.id;
        obj.refs = obj.refs.wrapping_add(1);
        dispatch(queue_mode, &e, submit, on_break, direct);
    }
}

/// 0x006f2e00: タグ0x31、オブジェクト＋真偽3個を送信する（ガードなし）。
/// 送信前に参照カウントを増やす。原典はキューモード分岐で早期復帰するが観測トレースは共通形と同一。
pub fn post_object_bools_31(object: &mut RefObj, a: bool, b: bool, c: bool, queue_mode: bool, submit: &mut dyn FnMut(&Event) -> bool, on_break: &mut dyn FnMut(), direct: &mut dyn FnMut(&Event)) {
    let mut e = Event::new(0x31);
    e.words[0] = object.id;
    e.words[1] = a as u32;
    e.words[2] = b as u32;
    e.words[3] = c as u32;
    object.refs = object.refs.wrapping_add(1);
    dispatch(queue_mode, &e, submit, on_break, direct);
}
