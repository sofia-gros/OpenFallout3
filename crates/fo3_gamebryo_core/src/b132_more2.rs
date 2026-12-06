//! B132 バンドル下書き（第3群）: 状態遷移・通知中心の原典本体群。
//!
//! 呼び先・大域値は名前付きシームとして分離し、計算トレースを原典どおりに保つ。

/// 原典アドレス 0x004244c0: 状態設定（シーム）の後、state>=4 なら
/// 通知（シーム）へ unk40 を渡す。
pub fn set_state_and_notify(state: i32, arg: i32, unk40: i32, set_state: &mut dyn FnMut(i32, i32), notify: &mut dyn FnMut(i32)) {
    set_state(state, arg);
    if state >= 4 {
        notify(unk40);
    }
}

/// 原典アドレス 0x004245b0: 補助呼び出し（シーム, arg0, arg1）の後、
/// 大域保持対象（シーム）の仮想呼び出しへ f0x11c を渡した結果を返す。
pub fn call_then_global_virtual(arg0: i32, arg1: i32, field_11c: i32, sub: &mut dyn FnMut(i32, i32), virtual_call: &dyn Fn(i32) -> i32) -> i32 {
    sub(arg0, arg1);
    virtual_call(field_11c)
}

/// 原典アドレス 0x004245e0: 書式化（シーム, 既定書式シーム値+value）を常に行い真を返す。
pub fn format_value_always_true(value: u32, format: &mut dyn FnMut(u32)) -> bool {
    format(value);
    true
}

/// 原典アドレス 0x00424600: 管理者（シーム）へ自分を通知する。
pub fn notify_manager_of_self(this: u32, notify: &mut dyn FnMut(u32)) {
    notify(this);
}

/// 原典アドレス 0x004249c0: 全アイテムを順に走査し、セマフォ count が 0 の
/// アイテムだけ Signal する（Signal は b132_list::sem_pair_signal と同一手順）。
pub fn signal_zero_count_items(
    items: &mut [super::b132_list::SemPair],
    release: &mut dyn FnMut(u32),
    increment: &mut dyn FnMut(&mut i32),
) {
    for item in items.iter_mut() {
        if item.count == 0 {
            super::b132_list::sem_pair_signal(item, release, increment);
        }
    }
}

/// 原典アドレス 0x00424d50: 型チェーン（シーム）が wanted を含めば obj を、
/// obj が null なら 0、含まなければ 0 を返す。
pub fn cast_if_kind_of(wanted: u32, obj: Option<u32>, object_type: &dyn Fn(u32) -> u32, parent_of: &dyn Fn(u32) -> u32) -> u32 {
    let obj = match obj {
        None => return 0,
        Some(o) => o,
    };
    if super::b132_calls::is_type_of(wanted, Some(obj), object_type, parent_of) {
        obj
    } else {
        0
    }
}

/// 原典アドレス 0x00424e10: out 参照の解放と差し替え。
/// *out があれば参照減算（シーム）が 0 を返したときに削除（シーム）し *out=0。
/// その後マップ検索（シーム、バケット=(key>>4)%1001）の結果を返す。
pub fn release_and_lookup(
    key: u32,
    out: &mut Option<u32>,
    decrement: &mut dyn FnMut(u32) -> i32,
    delete_this: &mut dyn FnMut(u32),
    map_lookup: &dyn Fn(u32, u32, &mut Option<u32>) -> bool,
) -> bool {
    if let Some(p) = *out {
        if decrement(p) == 0 {
            delete_this(p);
        }
        *out = None;
    }
    map_lookup((key >> 4) % 1001, key, out)
}

/// 原典アドレス 0x00424eb0: スレッド局所キャッシュ。
/// 自分がキャッシュ所有者（シーム値）と一致すればキャッシュ値（シーム値）、
/// でなければ子の value14（子が無ければ 0）。
pub fn cached_or_child_value(this: u32, cached_owner: u32, cached_value: u32, child_value: Option<u32>) -> u32 {
    if this == cached_owner {
        return cached_value;
    }
    child_value.unwrap_or(0)
}

/// 原典アドレス 0x00424fe0: リスト（シームで辿る）に番兵ノード（シーム値）が
/// 含まれれば obj を、obj が null なら 0、含まれなければ 0 を返す。
pub fn object_if_list_contains_sentinel(
    obj: Option<u32>,
    sentinel: u32,
    list_head: &dyn Fn(u32) -> u32,
    next_of: &dyn Fn(u32) -> u32,
) -> u32 {
    let obj = match obj {
        None => return 0,
        Some(o) => o,
    };
    let mut n = list_head(obj);
    while n != 0 {
        if n == sentinel {
            return obj;
        }
        n = next_of(n);
    }
    0
}

/// 原典アドレス 0x00425870: シェーダ基底生成。
/// 基底（シーム, arg）の後、unk34=false を代入し、シェーダ設定（シーム）を呼ぶ。
pub fn shader_derived_init(shader: u32, arg: i32, init_base: &mut dyn FnMut(i32), set_shader: &mut dyn FnMut(u32)) -> bool {
    init_base(arg);
    let unk34 = false;
    set_shader(shader);
    unk34
}

/// 原典アドレス 0x00425c80: 更新（シーム, a, b）の後、unk2C があり
/// フラグ bit4 が立っていれば bit4 を落として解放（シーム）を呼ぶ。
pub fn update_and_maybe_release(
    a: i32,
    b: i32,
    handle: Option<u32>,
    flags: &mut u8,
    update: &mut dyn FnMut(i32, i32),
    release: &mut dyn FnMut(u32),
) {
    update(a, b);
    if let Some(h) = handle {
        if (*flags & 4) != 0 {
            *flags &= !4;
            release(h);
        }
    }
}

/// 原典アドレス 0x00426260: value30 が真で unk0C!=6 なら子へ値（シーム）を送り、
/// 常にディスパッチ（シーム）へ子を渡す。
pub fn dispatch_child(value30: i32, unk0c: i32, child: u32, send_value: &mut dyn FnMut(u32, i32), dispatch: &mut dyn FnMut(u32)) {
    let value = value30;
    if value != 0 && unk0c != 6 {
        send_value(child, value);
    }
    dispatch(child);
}

/// 原典アドレス 0x00426290: 基底更新（シーム, a, b）の後、
/// ハンドラ通知（シーム）へ unk3c を渡す。
pub fn update_and_notify_handler(a: i32, b: i32, unk3c: u32, update: &mut dyn FnMut(i32, i32), notify: &mut dyn FnMut(u32)) {
    update(a, b);
    notify(unk3c);
}

/// 原典アドレス 0x00426340: 初期化呼び出し（シーム, argument）の後、
/// vtable（シーム値）、value28=value、value2C=0、value30=0 の順で代入する
/// （0x00424120 と代入順序が異なる別本体）。
pub fn owner911_init(value: u32, argument: i32, vtable: u32, init: &mut dyn FnMut(i32)) -> super::b132_more::Owner910 {
    init(argument);
    let mut r = super::b132_more::Owner910::default();
    r.vtable = vtable;
    r.value28 = value;
    r.value2c = 0;
    r.value30 = 0;
    r
}

/// 原典アドレス 0x004214b0 / 0x00421ea0 共通の先頭ノード排出ステップ。
/// head.next があれば、その内容を head へ移し、旧ノードを初期化して
/// クリーンアップ（シーム）と解放（シーム）を行う。無ければ head.item を 0 にする。
pub struct ItemNode {
    pub item: u32,
    pub next: Option<Box<ItemNode>>,
}

pub fn pop_head_node(head: &mut ItemNode, cleanup: &mut dyn FnMut(&mut ItemNode), deallocate: &mut dyn FnMut(u32)) {
    if let Some(mut node) = head.next.take() {
        head.next = node.next.take();
        head.item = node.item;
        node.next = None;
        cleanup(&mut node);
        deallocate(1); // ノード自体の解放（トークン 1 = node）
    } else {
        head.item = 0;
    }
}

/// 原典アドレス 0x004214b0: 先頭排出。最初に head.item があれば解放（シーム）し、
/// その後排出ステップを行う。
pub fn drain_one(head: &mut ItemNode, cleanup: &mut dyn FnMut(&mut ItemNode), deallocate_item: &mut dyn FnMut(u32), deallocate_node: &mut dyn FnMut(u32)) {
    if head.item != 0 {
        deallocate_item(head.item);
    }
    pop_head_node(head, cleanup, deallocate_node);
}

/// 原典アドレス 0x00421ea0: head が空（next 無し かつ item=0）になるまで
/// 排出ステップを繰り返す。
pub fn drain_all(head: &mut ItemNode, cleanup: &mut dyn FnMut(&mut ItemNode), deallocate_node: &mut dyn FnMut(u32)) {
    while !(head.next.is_none() && head.item == 0) {
        pop_head_node(head, cleanup, deallocate_node);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn state_notify_threshold() {
        let mut notified = None;
        set_state_and_notify(3, 1, 42, &mut |_, _| {}, &mut |v| notified = Some(v));
        assert_eq!(notified, None);
        set_state_and_notify(4, 1, 42, &mut |_, _| {}, &mut |v| notified = Some(v));
        assert_eq!(notified, Some(42));
    }

    #[test]
    fn signal_only_zero() {
        let mut items = [
            super::super::b132_list::SemPair { count: 0, semaphore: 1 },
            super::super::b132_list::SemPair { count: 2, semaphore: 2 },
            super::super::b132_list::SemPair { count: 0, semaphore: 3 },
        ];
        let mut released = Vec::new();
        signal_zero_count_items(&mut items, &mut |h| released.push(h), &mut |c| *c += 1);
        assert_eq!(released, vec![1, 3]);
        assert_eq!(items[0].count, 1);
        assert_eq!(items[1].count, 2);
    }

    #[test]
    fn release_and_lookup_order() {
        let mut out = Some(9u32);
        let mut deleted = false;
        let ok = release_and_lookup(
            0x12345,
            &mut out,
            &mut |_| 0,
            &mut |_| deleted = true,
            &|bucket, key, slot| {
                assert_eq!(bucket, (0x12345 >> 4) % 1001);
                assert_eq!(key, 0x12345);
                *slot = Some(77);
                true
            },
        );
        assert!(ok && deleted);
        assert_eq!(out, Some(77));
    }

    #[test]
    fn cached_value() {
        assert_eq!(cached_or_child_value(5, 5, 111, Some(222)), 111);
        assert_eq!(cached_or_child_value(5, 6, 111, Some(222)), 222);
        assert_eq!(cached_or_child_value(5, 6, 111, None), 0);
    }

    #[test]
    fn sentinel_search() {
        let next = |n: u32| if n < 3 { n + 1 } else { 0 };
        assert_eq!(object_if_list_contains_sentinel(Some(50), 3, &|_| 1, &next), 50);
        assert_eq!(object_if_list_contains_sentinel(Some(50), 9, &|_| 1, &next), 0);
        assert_eq!(object_if_list_contains_sentinel(None, 3, &|_| 1, &next), 0);
    }

    #[test]
    fn conditional_release() {
        let mut flags = 4u8;
        let mut rel = None;
        update_and_maybe_release(1, 2, Some(8), &mut flags, &mut |_, _| {}, &mut |h| rel = Some(h));
        assert_eq!(rel, Some(8));
        assert_eq!(flags, 0);
        let mut rel2 = None;
        update_and_maybe_release(1, 2, Some(8), &mut flags, &mut |_, _| {}, &mut |h| rel2 = Some(h));
        assert_eq!(rel2, None);
    }

    #[test]
    fn dispatch_rules() {
        let mut sent = None;
        let mut dispatched = None;
        dispatch_child(5, 6, 33, &mut |_, _| sent = Some(1), &mut |c| dispatched = Some(c));
        assert_eq!(sent, None);
        assert_eq!(dispatched, Some(33));
        let mut sent2 = None;
        dispatch_child(5, 1, 33, &mut |c, v| sent2 = Some((c, v)), &mut |_| {});
        assert_eq!(sent2, Some((33, 5)));
    }

    #[test]
    fn drain_behaviour() {
        // head(item=10) -> node(item=20) -> node(item=30)
        let mut head = ItemNode { item: 10, next: Some(Box::new(ItemNode { item: 20, next: Some(Box::new(ItemNode { item: 30, next: None })) })) };
        let mut freed_items = Vec::new();
        drain_one(&mut head, &mut |_| {}, &mut |i| freed_items.push(i), &mut |_| {});
        assert_eq!(freed_items, vec![10]);
        assert_eq!(head.item, 20);
        drain_all(&mut head, &mut |_| {}, &mut |_| {});
        assert_eq!(head.item, 0);
        assert!(head.next.is_none());
    }

    #[test]
    fn owner911_order_fields() {
        let r = owner911_init(66, 3, 0x9999, &mut |a| assert_eq!(a, 3));
        assert_eq!(r, super::super::b132_more::Owner910 { vtable: 0x9999, value28: 66, value2c: 0, value30: 0 });
    }
}
