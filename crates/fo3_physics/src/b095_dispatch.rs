//! 再帰イベント配送群（VA 008d5790 系）と bhk 小物ハンドラ。
//! ハンドラ関数ポインタは原典ではアドレス束縛のため、配送先の有無を bool seam で受ける。

/// 汎用イベントレコード（配送系で共有する形）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EventRec {
    pub owner: usize,
    pub count: u32,
    pub ty: u32,
    pub byte_val: u8,
    pub active: bool,
    pub f0c: bool,
    pub f10: i32,
    pub f14: i32,
    pub f18: i32,
    pub amount: f32,
    pub value_c: u32,
    pub value_10: u32,
    pub result: u32,
    pub recurse: bool,
    pub traversal: u32,
    pub int_value: i32,
}

/// 有効ゲート: 情報オブジェクトがあり、そのフラグに 2 が立っていること。
pub fn gate_enabled(info_flags: Option<u32>) -> bool {
    match info_flags {
        Some(f) => f & 2 != 0,
        None => false,
    }
}

/// VA 008d7650: ゲート付き再帰イベント配送。
/// unk1c を立て、任意の type-10 前段配送の後、type-0 レコードを配送する。
pub struct Dispatch7650State {
    pub unk1c: bool,
    pub calls: Vec<EventRec>,
}
pub fn f_008d7650(st: &mut Dispatch7650State, has_obj: bool, force: bool, info_flags: Option<u32>, obj_unk1c: bool, a2: u8, a3: bool, a4: i32, mode_flag: bool, has_pre_handler: bool, has_handler: bool, owner_id: usize) -> bool {
    let mut result = false;
    if has_obj && (force || gate_enabled(info_flags)) {
        st.unk1c = true;
        let mut ev = EventRec::default();
        ev.owner = owner_id;
        ev.byte_val = a2;
        if mode_flag {
            ev.ty = 10;
            if has_pre_handler {
                st.calls.push(ev);
            }
        }
        let mut flag = a3;
        if !obj_unk1c {
            flag = false;
        }
        ev.f0c = flag;
        ev.ty = 0;
        ev.f10 = a4;
        ev.f14 = 0;
        ev.f18 = 1;
        if has_handler {
            st.calls.push(ev);
        }
        result = true;
    }
    result
}

/// VA 008d7790: type-2 レコード（バイト引数）配送。
pub fn f_008d7790(calls: &mut Vec<EventRec>, has_first: bool, second: u8, third: bool, info_flags: Option<u32>, has_handler: bool) -> bool {
    let mut answer = false;
    if has_first && (third || gate_enabled(info_flags)) {
        let mut local = EventRec::default();
        local.byte_val = second;
        answer = true;
        local.count = 0;
        local.f10 = 2;
        local.ty = 2;
        if has_handler {
            calls.push(local);
        }
    }
    answer
}

/// VA 008d7880: type-3 レコード（値＋active）配送。
pub fn f_008d7880(calls: &mut Vec<EventRec>, has_obj: bool, value: u8, active: bool, force: bool, info_flags: Option<u32>, has_handler: bool) -> bool {
    let mut result = false;
    if has_obj && (force || gate_enabled(info_flags)) {
        result = true;
        let q = EventRec { count: 0, active, ty: 3, byte_val: value, ..Default::default() };
        if has_handler {
            calls.push(q);
        }
    }
    result
}

/// VA 008d7960: type-15 レコード（float 量＋active）配送。
pub fn f_008d7960(calls: &mut Vec<EventRec>, has_obj: bool, amount: f32, active: bool, force: bool, info_flags: Option<u32>, has_handler: bool) -> bool {
    let mut result = false;
    if has_obj && (force || gate_enabled(info_flags)) {
        result = true;
        let q = EventRec { count: 0, active, ty: 15, amount, ..Default::default() };
        if has_handler {
            calls.push(q);
        }
    }
    result
}

/// VA 008d79d0: traversal=0x10 文脈（float 値、recurse）配送。
pub fn f_008d79d0(calls: &mut Vec<EventRec>, has_obj: bool, value: f32, recurse: bool, force: bool, info_flags: Option<u32>, has_handler: bool) -> bool {
    let mut result = false;
    if has_obj && (force || gate_enabled(info_flags)) {
        result = true;
        let ctx = EventRec { count: 0, recurse, traversal: 0x10, amount: value, ..Default::default() };
        if has_handler {
            calls.push(ctx);
        }
    }
    result
}

/// VA 008d7ab0: type-0x0c レコード（unk0c=a1, unk04=a2）配送。ゲートは unk0c フィールドのビット 2。
pub fn f_008d7ab0(calls: &mut Vec<EventRec>, has_obj: bool, a1: u8, a2: u8, a3: u8, info_field: Option<u32>, has_handler: bool) -> bool {
    let mut r = false;
    if has_obj {
        let allowed = a3 != 0 || info_field.map(|f| f & 2 != 0).unwrap_or(false);
        if allowed {
            let ev = EventRec { byte_val: a2, count: 0, f10: 0x0c, value_c: a1 as u32, ty: 0x0c, ..Default::default() };
            r = true;
            if has_handler {
                calls.push(ev);
            }
        }
    }
    r
}

/// VA 008d7b20: type-4 レコード（値バイトは ctx[1]）配送。
pub fn f_008d7b20(calls: &mut Vec<EventRec>, has_obj: bool, value: u8, force: u8, info_field: Option<u32>, has_handler: bool) -> bool {
    let mut result = false;
    if has_obj {
        let allowed = force != 0 || info_field.map(|f| f & 2 != 0).unwrap_or(false);
        if allowed {
            result = true;
            let ctx = EventRec { count: 0, byte_val: value, ty: 4, f10: 4, ..Default::default() };
            if has_handler {
                calls.push(ctx);
            }
        }
    }
    result
}

/// VA 008d7c10: traversal=7 文脈（int 値、recurse）配送。
pub fn f_008d7c10(calls: &mut Vec<EventRec>, has_obj: bool, value: i32, recurse: u8, force: u8, info_flags: Option<u32>, has_handler: bool) -> bool {
    let mut result = false;
    if has_obj && (force != 0 || gate_enabled(info_flags)) {
        result = true;
        let ctx = EventRec { count: 0, recurse: recurse != 0, traversal: 7, int_value: value, ..Default::default() };
        if has_handler {
            calls.push(ctx);
        }
    }
    result
}

/// VA 008d7c80: type-8 問い合わせ配送。走査が書いた result != 0 を返す。
pub fn f_008d7c80(has_obj: bool, active: bool, force: bool, info_flags: Option<u32>, traversal_result: u32, has_handler: bool) -> bool {
    let mut result = false;
    if has_obj && (force || gate_enabled(info_flags)) {
        let mut q = EventRec { count: 0, active, ty: 8, result: 0, ..Default::default() };
        if has_handler {
            q.result = traversal_result;
        }
        result = q.result != 0;
    }
    result
}

/// VA 008d7d00: type-9 レコード（valueC=third, value10=second の順序に注意）配送。
pub fn f_008d7d00(calls: &mut Vec<EventRec>, has_obj: bool, second: u32, third: u32, active: bool, force: bool, info_flags: Option<u32>, has_handler: bool) -> bool {
    let mut result = false;
    if has_obj && (force || gate_enabled(info_flags)) {
        result = true;
        let q = EventRec { count: 0, active, ty: 9, value_c: third, value_10: second, ..Default::default() };
        if has_handler {
            calls.push(q);
        }
    }
    result
}

/// VA 008d90a0: フラグバイトを保持し、traversal=6 文脈（value = flag != 0）を配送する。
pub struct FlagDispatch {
    pub flag1e: u8,
    pub calls: Vec<EventRec>,
}
pub fn f_008d90a0(st: &mut FlagDispatch, has_obj_param: bool, flag_param: u8, has_handler: bool) {
    if st.flag1e != flag_param {
        st.flag1e = flag_param;
    }
    if has_obj_param {
        let ctx = EventRec { count: 0, recurse: true, traversal: 6, int_value: if st.flag1e != 0 { 1 } else { 0 }, ..Default::default() };
        if has_handler {
            st.calls.push(ctx);
        }
    }
}

/// VA 008d5990 / 008d59c0 共通: オブジェクト→結果→body を解決し、param の float を body フィールドへ書く。
/// field_sel: 0 なら f88 相当、1 なら f84 相当。解決できない場合は何もしない。
pub fn f_008d59xx(has_object: bool, has_result: bool, param_f0c: f32, body: &mut [f32; 2], field_sel: usize) {
    if !has_object {
        return;
    }
    if !has_result {
        return;
    }
    body[field_sel] = param_f0c;
}

/// VA 008d5790: 再帰シーングラフ通知。
/// q.f8 == 0 なら flags30 の 0x10 を落として 6 を立てる。親があれば cb を呼び、
/// q.f4 があれば子へ再帰する。木は (flags30, parent, children) の seam 表現。
pub struct NotifyNode {
    pub flags30: u32,
    pub parent: Option<usize>,
    pub children: Vec<usize>,
}
pub fn f_008d5790(nodes: &mut [NotifyNode], idx: Option<usize>, q_f8: u32, q_f4: u32, cb: &mut dyn FnMut(usize)) {
    let Some(i) = idx else { return };
    let parent = nodes[i].parent;
    if q_f8 == 0 {
        nodes[i].flags30 = (nodes[i].flags30 & !0x10) | 6;
    }
    if let Some(p) = parent {
        cb(p);
    }
    if q_f4 != 0 {
        let children = nodes[i].children.clone();
        for c in children {
            f_008d5790(nodes, Some(c), q_f8, q_f4, cb);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gate() {
        assert!(gate_enabled(Some(2)));
        assert!(!gate_enabled(Some(1)));
        assert!(!gate_enabled(None));
    }
    #[test]
    fn dispatch7650() {
        let mut st = Dispatch7650State { unk1c: false, calls: vec![] };
        let r = f_008d7650(&mut st, true, false, Some(2), false, 9, true, 42, true, true, true, 5);
        assert!(r);
        assert!(st.unk1c);
        assert_eq!(st.calls.len(), 2);
        assert_eq!(st.calls[0].ty, 10);
        assert_eq!(st.calls[1].ty, 0);
        assert!(!st.calls[1].f0c);
        assert_eq!(st.calls[1].f10, 42);
        assert_eq!(st.calls[1].f18, 1);
        let mut st2 = Dispatch7650State { unk1c: false, calls: vec![] };
        assert!(!f_008d7650(&mut st2, true, false, Some(0), true, 0, false, 0, false, false, true, 0));
    }
    #[test]
    fn family_records() {
        let mut calls = vec![];
        assert!(f_008d7790(&mut calls, true, 7, false, Some(2), true));
        assert_eq!(calls[0].ty, 2);
        assert_eq!(calls[0].byte_val, 7);
        assert!(f_008d7880(&mut calls, true, 3, true, false, Some(2), true));
        assert_eq!(calls[1].ty, 3);
        assert!(f_008d7960(&mut calls, true, 1.5, true, false, Some(2), true));
        assert_eq!(calls[2].ty, 15);
        assert_eq!(calls[2].amount, 1.5);
        assert!(f_008d7d00(&mut calls, true, 111, 222, true, false, Some(2), true));
        assert_eq!(calls[3].value_c, 222);
        assert_eq!(calls[3].value_10, 111);
        assert!(f_008d7c80(true, true, false, Some(2), 5, true));
        assert!(!f_008d7c80(true, true, false, Some(2), 0, true));
    }
    #[test]
    fn body_write() {
        let mut body = [0.0f32; 2];
        f_008d59xx(true, true, 3.25, &mut body, 0);
        assert_eq!(body[0], 3.25);
        f_008d59xx(true, false, 9.0, &mut body, 1);
        assert_eq!(body[1], 0.0);
        f_008d59xx(true, true, 9.0, &mut body, 1);
        assert_eq!(body[1], 9.0);
    }
    #[test]
    fn notify_recursion() {
        let mut nodes = vec![
            NotifyNode { flags30: 0x10, parent: None, children: vec![1] },
            NotifyNode { flags30: 0x10, parent: Some(0), children: vec![] },
        ];
        let mut cbs = vec![];
        f_008d5790(&mut nodes, Some(0), 0, 1, &mut |p| cbs.push(p));
        assert_eq!(nodes[0].flags30, 6);
        assert_eq!(nodes[1].flags30, 6);
        assert_eq!(cbs, vec![0]);
    }
    #[test]
    fn flag_dispatch() {
        let mut st = FlagDispatch { flag1e: 0, calls: vec![] };
        f_008d90a0(&mut st, true, 1, true);
        assert_eq!(st.flag1e, 1);
        assert_eq!(st.calls[0].traversal, 6);
        assert_eq!(st.calls[0].int_value, 1);
    }
}

/// VA 008d5990: body フィールド f88 相当への書き込み。
pub fn f_008d5990(has_object: bool, has_result: bool, param_f0c: f32, body: &mut [f32; 2]) {
    f_008d59xx(has_object, has_result, param_f0c, body, 0);
}

/// VA 008d59c0: body フィールド f84 相当への書き込み。
pub fn f_008d59c0(has_object: bool, has_result: bool, param_f0c: f32, body: &mut [f32; 2]) {
    f_008d59xx(has_object, has_result, param_f0c, body, 1);
}
