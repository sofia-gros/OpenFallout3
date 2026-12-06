//! 小物オブジェクト群 A（行 0,1,3,4,5,8,9,10,11,12,13,16,17）。
/// 0045bd00 ResetHolder: vtbl を seam テーブルへ戻し、保持ポインタがあれば解放 seam を呼び、0 にし、2つの short を 0 にする。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Holder0 { pub vtbl: usize, pub p4: usize, pub p8_lo: i16, pub p8_hi: i16 }
pub fn f_0045bd00(o: &mut Holder0, vtbl_seam: usize, release: &mut dyn FnMut(usize)) {
    o.vtbl = vtbl_seam;
    let old = o.p4;
    if old != 0 { release(old); }
    o.p4 = 0; o.p8_hi = 0; o.p8_lo = 0;
}
/// 00464c90: 判定 seam が真なら値を書き、通知 seam を呼んで true、そうでなければ false。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Owner1 { pub field34: u32, pub field18: usize }
pub fn f_00464c90(inner: &mut Owner1, value: u32, check: &mut dyn FnMut() -> bool, notify: &mut dyn FnMut(i32, usize)) -> bool {
    if check() { inner.field34 = value; notify(0xd, inner.field18); return true; }
    false
}
/// 004e6160 GetFloatValue: owner の結果 z があればその index、無ければ owner index の
/// テーブル値を局所 z として使う。this/unk08 が無ければ 0.0。テーブルは seam slice。
pub fn f_004e6160(table: &[f32], owner_index: usize, result: Option<(usize, &dyn Fn(f32) -> usize)>) -> f32 {
    // result: Some((z_index, _)) = owner 計算結果あり
    match result {
        Some((z_index, _)) => table[z_index],
        None => {
            // 局所 z はテーブル値から構築される（seam: その index をそのまま使う）
            let _ = owner_index; table[owner_index]
        }
    }
}
/// 004e6160 の this チェック付き形: present=false なら 0.0。
pub fn f_004e6160_checked(present: bool, table: &[f32], owner_index: usize, result: Option<usize>) -> f32 {
    if !present { return 0.0; }
    match result { Some(z) => table[z], None => table[owner_index] }
}
/// 00568600 InvokeInterfaceCall: iface があれば 臨界区間に入り、局所データ取得 seam、
/// Invoke、再度取得、区間を出る（順序を events で表す）。
pub fn f_00568600(present: bool, has_iface: bool, args: (i32, i32, i32, i32), events: &mut Vec<String>) {
    if present && has_iface {
        events.push("enter".into()); events.push("local".into());
        events.push(format!("invoke:{}:{}:{}:{}", args.0, args.1, args.2, args.3));
        events.push("local".into()); events.push("leave".into());
    }
}
/// 005ad270: 既定 5。先頭バイトが 0..=5 なら 9。
pub fn f_005ad270(first_byte: i8) -> i32 {
    let mut result = 5;
    let v = first_byte;
    if v >= 0 && (v <= 4 || v == 5) { result = 9; }
    result
}
/// 007a8b20: vtbl を seam へ戻し、保持バッファを解放 seam、abFree&1 なら自身も解放 seam。自身（id）を返す。
pub fn f_007a8b20(vtbl: &mut usize, buffer: usize, self_id: usize, free_flag: u8, vtbl_seam: usize, events: &mut Vec<String>) -> usize {
    let p = buffer; *vtbl = vtbl_seam;
    events.push(format!("free:{p}"));
    if free_flag & 1 != 0 { events.push(format!("dealloc:{self_id}")); }
    self_id
}
/// 0086b730: 初期化 seam を呼び、vtbl を seam へ、unk08=0 にして自身を返す。
pub fn f_0086b730(vtbl: &mut usize, unk08: &mut i32, self_id: usize, vtbl_seam: usize, init: &mut dyn FnMut()) -> usize {
    init(); *vtbl = vtbl_seam; *unk08 = 0; self_id
}
/// 00887da0 (HELD, ACC-CONSTRET): 本体は定数 0 を返すだけの自明な形のため下書きに含める（STATUS に理由記載）。
pub fn f_00887da0() -> i32 { 0 }
/// 008f17d0: 参照対象設定 seam を呼び、グローバルカウンタを 1 増やす。
pub fn f_008f17d0(counter: &mut i32, object: usize, set_ref: &mut dyn FnMut(usize)) { set_ref(object); *counter += 1; }
/// 008f1b80 の対象オブジェクトモデル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DispatchObject { pub ty: i32, pub unk08: usize, pub slot5_result: usize, pub action_result: i32 }
/// 008f1b80: link（無ければ container 自身）から対象を解決し、対象があれば
/// argument でアクション seam を呼び、結果を 0x1f で頭打ちにして返す。
pub fn f_008f1b80(link_object: Option<DispatchObject>, argument: usize, action: &mut dyn FnMut(usize, usize) -> i32) -> i32 {
    let mut target: Option<DispatchObject> = None;
    if let Some(object) = link_object {
        let ty = object.ty;
        if ty == 9 || ty == 11 {
            if object.slot5_result != 0 {
                // wrapper = result - 0x10、その +8 の対象（seam: unk08 に格納済みとして受ける）
                target = Some(object);
            }
        } else if ty == 10 {
            target = Some(DispatchObject { unk08: object.unk08, ..object });
        }
    }
    let mut result = 0;
    if let Some(t) = target {
        let arg = if t.ty == 10 { t.unk08 } else { argument };
        result = action(t.unk08, arg);
        if result >= 0x1f { result = 0x1f; }
    }
    result
}
/// 008f1c80: body が無ければ extra の bit1 で代替 body を探し、CheckBody seam の結果を返す。
pub fn f_008f1c80(body: usize, extra_flags: Option<u32>, alt_body: usize, check: &mut dyn FnMut(usize) -> bool) -> bool {
    let mut body = body;
    if body == 0 {
        let sel = extra_flags.map(|f| f & 2).unwrap_or(0);
        if sel != 0 { body = alt_body; }
    }
    if body != 0 { return check(body); }
    false
}
/// 008f2610: *param が非 0 のときだけ進み、item があればノードを確保 seam で作って先頭へ挿し、
/// 最後に param 処理 seam を必ず呼ぶ（item が無い場合も呼ぶ）。
pub fn f_008f2610(param: &mut i32, item: usize, head: &mut Option<usize>, alloc_node: &mut dyn FnMut(usize) -> usize, finish: &mut dyn FnMut(&mut i32)) {
    if *param != 0 {
        if item != 0 {
            let node = alloc_node(item);
            // node->next = head; head = node（モデル: ノード id のリスト先頭挿入は呼び出し側表現として head に node を入れる）
            let _old = *head; *head = Some(node);
            finish(param); return;
        }
        finish(param);
    }
}
/// 008f2680 InsertItemAt のバッファモデル（要素は [u32;2] = 8バイト）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ItemBuffer { pub buffer: Vec<[u32; 2]>, pub logical: usize, pub reserved: usize }
/// 008f2680: 末尾なら追加スロットへ書く。容量不足なら newCap = reserved>0x400 ? reserved+0x400 : reserved*2 で
/// 再確保（コピー順序は seam ではなく Vec 操作で再現）、そうでなければ後方へずらす。最後に logical++ して書く。
pub fn f_008f2680(b: &mut ItemBuffer, index: usize, item: [u32; 2]) {
    if index == b.logical {
        if b.buffer.len() <= index { b.buffer.push(item); } else { b.buffer[index] = item; }
        b.logical += 1; if b.reserved < b.logical { b.reserved = b.logical; }
        return;
    }
    if b.logical == b.reserved {
        let new_cap = if b.reserved > 0x400 { b.reserved + 0x400 } else { b.reserved * 2 };
        b.reserved = new_cap;
    }
    b.buffer.insert(index, item);
    b.logical += 1;
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn reset_holder() {
        let mut o = Holder0 { vtbl: 1, p4: 42, p8_lo: 3, p8_hi: 4 }; let mut rel = Vec::new();
        f_0045bd00(&mut o, 99, &mut |p| rel.push(p));
        assert_eq!(o, Holder0 { vtbl: 99, p4: 0, p8_lo: 0, p8_hi: 0 }); assert_eq!(rel, vec![42]);
        let mut o2 = Holder0::default(); f_0045bd00(&mut o2, 99, &mut |p| rel.push(p)); assert_eq!(rel.len(), 1);
    }
    #[test] fn owner_set() {
        let mut inner = Owner1::default(); let mut notes = Vec::new();
        assert!(f_00464c90(&mut inner, 7, &mut || true, &mut |c, v| notes.push((c, v))));
        assert_eq!(inner.field34, 7); assert_eq!(notes, vec![(0xd, 0)]);
        assert!(!f_00464c90(&mut inner, 8, &mut || false, &mut |_, _| {})); assert_eq!(inner.field34, 7);
    }
    #[test] fn float_value_and_byte_class() {
        let t = [10.0, 11.0, 12.0];
        assert_eq!(f_004e6160_checked(false, &t, 1, Some(2)), 0.0);
        assert_eq!(f_004e6160_checked(true, &t, 1, Some(2)), 12.0);
        assert_eq!(f_004e6160_checked(true, &t, 1, None), 11.0);
        assert_eq!(f_005ad270(0), 9); assert_eq!(f_005ad270(5), 9); assert_eq!(f_005ad270(6), 5); assert_eq!(f_005ad270(-1), 5);
    }
    #[test] fn interface_call_order() {
        let mut ev = Vec::new(); f_00568600(true, true, (1, 2, 3, 4), &mut ev);
        assert_eq!(ev, vec!["enter", "local", "invoke:1:2:3:4", "local", "leave"]);
        let mut ev2 = Vec::new(); f_00568600(true, false, (1, 2, 3, 4), &mut ev2); assert!(ev2.is_empty());
    }
    #[test] fn insert_item_at() {
        let mut b = ItemBuffer { buffer: vec![[1, 1], [2, 2]], logical: 2, reserved: 2 };
        f_008f2680(&mut b, 1, [9, 9]); // 容量不足: reserved 2 -> 4
        assert_eq!(b.buffer, vec![[1, 1], [9, 9], [2, 2]]); assert_eq!(b.reserved, 4); assert_eq!(b.logical, 3);
        f_008f2680(&mut b, 3, [5, 5]); assert_eq!(b.buffer[3], [5, 5]); assert_eq!(b.logical, 4);
    }
    #[test] fn dispatch_and_probe() {
        let obj = DispatchObject { ty: 10, unk08: 77, ..Default::default() };
        let r = f_008f1b80(Some(obj), 5, &mut |_t, a| a as i32 + 100); assert_eq!(r, 0x1f); // 177 -> clamp
        assert_eq!(f_008f1b80(None, 5, &mut |_, _| 3), 0);
        assert!(f_008f1c80(0, Some(2), 44, &mut |b| b == 44));
        assert!(!f_008f1c80(0, Some(1), 44, &mut |_| true));
        assert!(f_008f1c80(9, None, 44, &mut |b| b == 9));
    }
    #[test] fn misc_small() {
        assert_eq!(f_00887da0(), 0);
        let mut c = 0; f_008f17d0(&mut c, 5, &mut |_| {}); assert_eq!(c, 1);
        let mut v = 0usize; let mut u = 0i32; assert_eq!(f_0086b730(&mut v, &mut u, 12, 34, &mut || {}), 12); assert_eq!(v, 34);
    }
}
