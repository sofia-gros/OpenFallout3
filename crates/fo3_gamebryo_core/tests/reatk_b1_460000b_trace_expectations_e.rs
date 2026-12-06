//! 波B1-7b m09/m10 のトレース期待値テスト（原典本体のトレースだけから実装前に確定）。
use fo3_gamebryo_core::reatk_b1_460000b::m09::*;
use fo3_gamebryo_core::reatk_b1_460000b::m10::*;
use std::cell::RefCell;
use std::rc::Rc;

// ---------- m09 ----------

#[test]
fn e400_find_by_type_in_container() {
    // 0x0047e400: 種別一致フォームをコンテナから探し、実効個数を count へ書く。
    let owner = TypeOwner {
        container: Some(vec![
            Some(TypeEntry { count: 2, delta: 0, form: 0 }),
            Some(TypeEntry { count: 3, delta: 0, form: 1 }),
            None,
        ]),
        entries: vec![Some(TypeEntry { count: 0, delta: 10, form: 1 }), None],
        forms: vec![1, 7],
        contains: Box::new(|_| false),
    };
    let mut count = -1;
    assert_eq!(find_by_type(&owner, 7, &mut count), Some(1));
    // 一致エントリがあり delta+count=13 が非0なので 13。
    assert_eq!(count, 13);
    let mut count2 = -1;
    assert_eq!(find_by_type(&owner, 9, &mut count2), None);
    assert_eq!(count2, -1);
}

#[test]
fn e400_find_by_type_in_entries_only() {
    // コンテナに無くエントリだけにある場合、コンテナ未収載かつ delta>0 で count に書く。
    let owner = TypeOwner {
        container: Some(vec![Some(TypeEntry { count: 1, delta: 0, form: 0 }), None]),
        entries: vec![Some(TypeEntry { count: 0, delta: 6, form: 1 }), None],
        forms: vec![1, 7],
        contains: Box::new(|_| false),
    };
    let mut count = -1;
    assert_eq!(find_by_type(&owner, 7, &mut count), Some(1));
    assert_eq!(count, 6);
}

#[test]
fn f10_drop_refs_and_delete_empty_entry() {
    // 0x00474f10: キー一致エントリから count 個だけ参照を落とし、空になれば除去＋削除。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut seams = DropSeams {
        remove_ref: Box::new(|e| { e.refs.remove(0); }),
        delete_entry: Box::new(move |e| l2.borrow_mut().push(e)),
    };
    let mut list = RefEntryList::new(vec![(5, 3), (6, 1)]);
    list.drop_refs(Some(5), 2, &mut seams);
    assert_eq!(list.entries[0].refs.len(), 1);
    assert!(log.borrow().is_empty());
    list.drop_refs(Some(5), 5, &mut seams);
    assert_eq!(log.borrow().clone(), vec![0]);
    assert_eq!(list.remaining_keys(), vec![6]);
    // キーが無ければ無動作。
    list.drop_refs(None, 1, &mut seams);
    assert_eq!(list.remaining_keys(), vec![6]);
}

#[test]
fn e310_find_by_key() {
    // 0x0047e310: 47e400 と同形だが一致判定は key_of(form) seam。
    let owner = KeyOwner {
        container: Some(vec![
            Some(KeyEntry { count: 4, delta: 0, form: 0 }),
            Some(KeyEntry { count: 5, delta: 0, form: 1 }),
            None,
        ]),
        entries: vec![None],
        key_of: Box::new(|f| (f * 100) as i32),
        contains: Box::new(|_| false),
    };
    let mut out = -1;
    assert_eq!(find_by_key(&owner, 100, &mut out), Some(1));
    assert_eq!(out, 5);
    let mut out2 = -1;
    assert_eq!(find_by_key(&owner, 999, &mut out2), None);
    assert_eq!(out2, -1);
}

#[test]
fn e910_find_leveled_form() {
    // 0x0047e910: コンテナ内で対象より前に現れるレベルドフォームの数が index。
    // その index を返す追加リストを持つエントリのフォームを返す。
    let owner = LevOwner {
        container: Some(vec![
            Some(LevEntry { form: 10 }),
            Some(LevEntry { form: 20 }),
            Some(LevEntry { form: 30 }),
            None,
        ]),
        entries: vec![Some(LevInvEntry { form: 99, extras: vec![Some(7)] }), None],
        is_leveled: Box::new(|f| f == 10 || f == 20 || f == 30),
        extra_index: Box::new(|x| if x == 7 { 1 } else { 0 }),
    };
    // 対象 20 の index は 1（前にレベルドが1件）。extra 7 の index も 1 → フォーム 99。
    assert_eq!(find_leveled(&owner, Some(20)), Some(99));
    assert_eq!(find_leveled(&owner, None), None);
    // 対象がコンテナに無い場合 index は総数 3 になり一致しない。
    assert_eq!(find_leveled(&owner, Some(40)), None);
}

#[test]
fn a0_clear_holder() {
    // 0x004609a0: flag を立て、cur/next を Clear→解放し、extra を解放する。
    // Clear は種別→スロット番号（0x14→1, 0x15→4, 他は種別そのまま）で
    // slots[s] が対象アイテムと一致すれば空にする。
    let log = Rc::new(RefCell::new(Vec::new()));
    let l2 = log.clone();
    let mut seams = HolderSeams {
        release: Box::new(move |slot: &mut Option<HolderObj>| {
            if let Some(o) = slot { l2.borrow_mut().push(o.token); }
            *slot = None;
        }),
    };
    let mut slots: Vec<Option<usize>> = vec![None; 14];
    slots[1] = Some(500);
    slots[4] = Some(600);
    let mut holder = Holder {
        flag: false,
        slots,
        cur: Some(HolderObj { type_id: 0x14, item: Some(500), token: 50 }),
        next: Some(HolderObj { type_id: 0x15, item: Some(600), token: 60 }),
        extra: [Some(HolderObj { type_id: 0x20, item: None, token: 70 }), None],
    };
    holder.clear(&mut seams);
    assert!(holder.flag);
    assert_eq!(holder.slots[1], None);
    assert_eq!(holder.slots[4], None);
    assert_eq!(holder.cur, None);
    assert_eq!(holder.next, None);
    assert_eq!(holder.extra[0], None);
    assert_eq!(log.borrow().clone(), vec![50, 60, 70]);
}

// ---------- m10 ----------

#[test]
fn d70_rewrites_platform_and_language_segments() {
    // 0x00478d70: 区切り文字に続くプラットフォーム節と言語節を置換する。
    let tables = PathTables {
        platform_names: ["english", "french", "german", "italian"].map(|s| s.to_string()),
        lang_names: ["b", "x", "y", "z", "w"].map(|s| s.to_string()),
    };
    let seams = PathSeams { platform: Box::new(|| 1), language: Box::new(|| 2) };
    let (out, changed) = rewrite_path("a\\english\\b\\french\\c", 260, &tables, &seams);
    assert!(changed);
    assert_eq!(out, "a\\french\\y\\french\\c");
}

#[test]
fn d70_no_match_copies_path() {
    let tables = PathTables {
        platform_names: ["english", "french", "german", "italian"].map(|s| s.to_string()),
        lang_names: ["b", "x", "y", "z", "w"].map(|s| s.to_string()),
    };
    let seams = PathSeams { platform: Box::new(|| 0), language: Box::new(|| 0) };
    let (out, changed) = rewrite_path("plain\\path\\file", 260, &tables, &seams);
    assert!(!changed);
    assert_eq!(out, "plain\\path\\file");
    let (out2, changed2) = rewrite_path("", 260, &tables, &seams);
    assert!(!changed2);
    assert_eq!(out2, "");
}
