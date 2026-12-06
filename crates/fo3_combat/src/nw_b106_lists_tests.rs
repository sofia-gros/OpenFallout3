
    use super::*;

    #[test]
    fn chain_breaks_on_missing_item() {
        // item 無しノードで break し、それ以降は通知しない。
        let list = [
            Some(ChainNode { item: Some((1, Some(10))) }),
            Some(ChainNode { item: None }),
            Some(ChainNode { item: Some((2, Some(20))) }),
        ];
        let mut notified = vec![];
        chain_clear_kind7(Some(&list), &|_| Some(7), &mut |c| notified.push(c));
        assert_eq!(notified, vec![10]);
    }

    #[test]
    fn chain_no_holder_noop_and_kind_filter() {
        let mut notified = vec![];
        chain_clear_kind7(None, &|_| Some(7), &mut |c| notified.push(c));
        assert!(notified.is_empty());
        let list = [Some(ChainNode { item: Some((1, Some(10))) })];
        chain_clear_kind7(Some(&list), &|_| Some(3), &mut |c| notified.push(c));
        assert!(notified.is_empty());
    }

    #[test]
    fn any_enabled_second_list_breaks_on_null() {
        // 第2リスト: item 無しで break するので後ろの有効要素は見ない。
        let second = [None, Some(EnabledItem { form_id: 1, form_enabled: true })];
        assert!(!any_enabled_item(&[], &second, false, &|_| false));
        let second2 = [Some(EnabledItem { form_id: 1, form_enabled: true })];
        assert!(any_enabled_item(&[], &second2, false, &|_| false));
    }

    #[test]
    fn any_enabled_filter_excludes() {
        let first = [Some(EnabledItem { form_id: 9, form_enabled: true })];
        assert!(!any_enabled_item(&first, &[], true, &|id| id == 9));
        assert!(any_enabled_item(&first, &[], true, &|_| false));
        assert!(any_enabled_item(&first, &[], false, &|_| true));
    }

    #[test]
    fn registry_collect_and_cap() {
        let mut reg = BoneRegistry::new();
        let leaf = BoneNode { id: 42, present: true, ..Default::default() };
        reg.collect(Some(&leaf), false, &mut |_| {});
        assert_eq!(reg.count, 1);
        assert_eq!(reg.bones[0], 42);
        // preserve=false の再収集は全消去から始まる。
        reg.collect(Some(&leaf), false, &mut |_| {});
        assert_eq!(reg.count, 1);
        assert_eq!(reg.bones[0], 42);
        // 上限: count=256 の状態で present ノードを集めると警告する。
        reg.count = 256;
        let mut warned = None;
        reg.collect(Some(&leaf), true, &mut |c| warned = Some(c));
        assert_eq!(warned, Some(256));
    }

    #[test]
    fn registered_bone_search() {
        let mut node = BoneNode { present: true, kind: 1, has_skin: true, ..Default::default() };
        node.skin_bones = vec![5, 6];
        assert!(node_uses_registered_bone(Some(&node), &[6]));
        assert!(!node_uses_registered_bone(Some(&node), &[7]));
        assert!(!node_uses_registered_bone(None, &[6]));
    }

    #[test]
    fn remove_by_key_stops_at_null() {
        let list = [Some(1), None, Some(2)];
        let mut removed = vec![];
        assert_eq!(list_remove_by_key(&list, 2, &mut |i| removed.push(i)), None);
        assert!(removed.is_empty());
        assert_eq!(list_remove_by_key(&list, 1, &mut |i| removed.push(i)), Some(0));
        assert_eq!(removed, vec![0]);
    }

    #[test]
    fn small_predicates() {
        assert!(state_is_active(2, true));
        assert!(!state_is_active(6, true));
        assert!(state_is_active(6, false));
        assert!(field_is_one(1));
        assert!(!field_is_one(2));
        assert!(child_table_present(true, Some(3)));
        assert!(!child_table_present(true, None));
        assert!(list_contains(true, true, 0));
        assert!(!list_contains(true, true, -1));
        assert!(set_contains(true, 5));
        assert!(!set_contains(false, 5));
    }

    #[test]
    fn item_usable_paths() {
        assert!(!item_usable(1, true, true, true, None));
        assert!(!item_usable(0, true, false, false, None));
        assert!(item_usable(0, true, false, true, None));
        assert!(!item_usable(0, false, false, false, Some(false)));
        assert!(item_usable(0, false, false, false, Some(true)));
        assert!(!item_usable(0, false, false, false, None));
    }

    #[test]
    fn kind_special_flags_gate() {
        // flags に 0xdc/0x3d00 が無ければ alternate を見ず normal を使う。
        assert!(kind_is_special(true, 0, Some(7), Some(3), true) == false);
        assert!(kind_is_special(true, 0x100, Some(7), Some(3), true));
        assert!(kind_is_special(true, 0, None, Some(20), true));
        assert!(!kind_is_special(false, 0x100, Some(7), Some(7), true));
    }

    #[test]
    fn dispatch_routes() {
        let log = std::cell::RefCell::new(vec![]);
        dispatch_by_form_type(0x28, true, &mut || log.borrow_mut().push("p"), &mut || log.borrow_mut().push("d"));
        dispatch_by_form_type(0x28, false, &mut || log.borrow_mut().push("p"), &mut || log.borrow_mut().push("d"));
        dispatch_by_form_type(0x19, true, &mut || log.borrow_mut().push("p"), &mut || log.borrow_mut().push("d"));
        dispatch_by_form_type(0x10, true, &mut || log.borrow_mut().push("p"), &mut || log.borrow_mut().push("d"));
        assert_eq!(*log.borrow(), vec!["p", "d", "d"]);
    }

    #[test]
    fn pair_cleanup_order() {
        let mut st = PairCleanup { state0b8: 9, state11c: 9, first: Some(1), second: Some(2) };
        let log = std::cell::RefCell::new(vec![]);
        pair_cleanup(&mut st, &mut || log.borrow_mut().push(0), &mut |id| log.borrow_mut().push(id as i32));
        assert_eq!(st.state0b8, 0);
        assert_eq!(st.state11c, 0);
        assert_eq!(*log.borrow(), vec![0, 1, 2]);
        assert!(st.first.is_none() && st.second.is_none());
    }
