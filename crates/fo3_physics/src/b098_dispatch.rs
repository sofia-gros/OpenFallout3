//! リスナー配信・問い合わせ初期化など、順序が本質の関数の下書き群。
//! タイマー計測コールバックは seam (引数クロージャ) として分離する。
use crate::b098_vecmath::V4;

/// 逆順に非 null リスナーへ配信する共通形。
/// 00988230/009882e0/00988390 (所有者リスナー) と
/// 00988580 系 (ワールドの接触リスナー群) は、対象リストとイベント種別が違うだけで
/// 「末尾から先頭へ、null を飛ばし、計測に挟んで呼ぶ、最後に後片付け seam」という同一トレースを持つ。
pub fn dispatch_reverse<T>(
    listeners: &[Option<T>],
    timer: &mut dyn FnMut(&str),
    timer_tag: &str,
    call: &mut dyn FnMut(&T),
    cleanup: &mut dyn FnMut(),
) {
    let mut i = listeners.len() as i32 - 1;
    while i >= 0 {
        if let Some(item) = &listeners[i as usize] {
            timer(timer_tag);
            call(item);
            timer("end");
        }
        i -= 1;
    }
    cleanup();
}

/// 00988c60: イベントの unused08 を 0 にしてから phantom リスナーへ逆順配信する差分。
pub fn dispatch_phantom_clear_field<T>(
    listeners: &[Option<T>],
    unused08: &mut i32,
    timer: &mut dyn FnMut(&str),
    call: &mut dyn FnMut(&T),
    cleanup: &mut dyn FnMut(),
) {
    *unused08 = 0;
    dispatch_reverse(listeners, timer, "phantom", call, cleanup);
}
/// 00988d10: イベントの unk10 を 0 にしてから接触リスナーへ逆順配信する差分。
pub fn dispatch_contact_clear_field<T>(
    listeners: &[Option<T>],
    unk10: &mut i32,
    timer: &mut dyn FnMut(&str),
    call: &mut dyn FnMut(&T),
    cleanup: &mut dyn FnMut(),
) {
    *unk10 = 0;
    dispatch_reverse(listeners, timer, "contact", call, cleanup);
}

/// 009880d0: リストが存在する場合のみ逆順に、非 null へ計測付きで呼ぶ (後片付けなし)。
pub fn dispatch_optional_reverse<T>(list: Option<&[Option<T>]>, call: &mut dyn FnMut(&T)) {
    if let Some(list) = list {
        let mut i = list.len() as i32 - 1;
        while i >= 0 {
            if let Some(item) = &list[i as usize] { call(item); }
            i -= 1;
        }
    }
}

/// 00985e20: 一致ペアを全て除去 (除去時に i を戻す) した後、seam 呼び出しと Push。
pub fn f00985e20(pairs: &mut Vec<(i32, i32)>, first: i32, second: i32, seam: &mut dyn FnMut(i32, i32)) {
    let mut i = 0usize;
    while i < pairs.len() {
        if pairs[i].0 == first && pairs[i].1 == second {
            pairs.remove(i);
            // 元は i-- して再評価する。remove 後は同じ位置を再検査するのが等価。
            continue;
        }
        i += 1;
    }
    seam(first, second);
    pairs.push((first, second));
}

/// 00987bc0: 0xff でない要素の添字を u16 で追加する。
pub fn f00987bc0(data: &[u16], out: &mut Vec<u16>) {
    for (i, v) in data.iter().enumerate() {
        if *v != 0xff { out.push(i as u16); }
    }
}

/// 00981750: enabled==0 なら motion seam へ 0、そうでなければ 2。
pub fn f00981750(enabled: i32, motion_set: &mut dyn FnMut(i32)) {
    if enabled == 0 { motion_set(0); return; }
    motion_set(2);
}

/// 00981190: skip でない場合のみ 2 つの seam を順に呼ぶ。
pub fn f00981190(skip: bool, value6c: i32, sort_seam: &mut dyn FnMut(i32), init_seam: &mut dyn FnMut()) {
    if !skip {
        sort_seam(value6c);
        init_seam();
    }
}

/// 00981680: 基準値によるペア比較。base/target 解決は seam 引数。
pub fn f00981680(left: (i32, i32), right: (i32, i32), value_of: &dyn Fn(i32) -> f32) -> bool {
    let va = value_of(left.0);
    let vb = value_of(left.1);
    let vc = value_of(right.0);
    let vd = value_of(right.1);
    if va < vc { return true; }
    if va == vc { return vb < vd; }
    false
}

/// 009843e0 / 009844e0 の問い合わせ入力組み立て。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct QueryInput { pub pos: V4, pub flag: bool, pub data: usize }
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct BuiltQuery { pub pos: V4, pub count: i32, pub data: usize, pub stride: i32, pub user: usize, pub linked14: usize, pub linked10: usize }
pub fn build_query(input: &QueryInput, linked: Option<(usize, usize)>, user: usize) -> BuiltQuery {
    let linked14 = linked.map(|l| l.0).unwrap_or(0);
    let linked10 = if input.flag { linked.map(|l| l.1).unwrap_or(0) } else { 0 };
    BuiltQuery { pos: input.pos, count: 1, data: input.data, stride: 0x10, user, linked14, linked10 }
}

/// 00986d30: 接触レコード組み立て。flags=0xffff、所有者と両入力を保持する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ContactRecord { pub flags: u32, pub first_input: usize, pub second_input: usize, pub first_contact: usize, pub second_contact: usize, pub owner: usize }
pub fn build_contact_record(owner: usize, m58: usize, m5c: usize, first_input: usize, second_input: usize) -> ContactRecord {
    ContactRecord { flags: 0xffff, second_input, first_contact: m58, second_contact: m5c, owner, first_input }
}

/// 0098c2b0: 項目から対応ノードへ姿勢を写し、sub_type!=0 なら速度も直接写す (そうでなければ変換 seam)。
/// ノード引き当て (item のオフセット + ctx オフセット) は呼び出し側が対応列として渡す。
pub struct ItemC2b0 { pub q: V4, pub v: V4, pub sub_type: i32 }
pub struct NodeC2b0 { pub q: V4, pub t: V4 }
pub fn f0098c2b0(items: &[ItemC2b0], nodes: &mut [NodeC2b0], convert: &mut dyn FnMut(&mut NodeC2b0, &V4)) {
    for (item, node) in items.iter().zip(nodes.iter_mut()) {
        node.q = item.q;
        if item.sub_type != 0 { node.t = item.v; } else { convert(node, &item.v); }
    }
}

/// 0098caa0: target に一致する entry を走査し、a の種別が 7 でなければ a の id、そうなら b の id で
/// Removed seam を呼び、末尾要素で詰めて i を戻す (再検査)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EntryCaa0 { pub a: usize, pub b: usize, pub a_type: i32, pub a_id: i32, pub b_id: i32, pub sub: i32 }
pub fn f0098caa0(entries: &mut Vec<EntryCaa0>, target: usize, removed: &mut dyn FnMut(i32, i32)) {
    let mut i = 0usize;
    while i < entries.len() {
        let e = entries[i];
        if e.a == target || e.b == target {
            let id = if e.a_type != 7 { e.a_id } else { e.b_id };
            removed(id, e.sub);
            let last = entries.pop().unwrap();
            if i < entries.len() { entries[i] = last; }
            continue; // 元の i-- 相当: 同じ位置を再検査
        }
        i += 1;
    }
}
