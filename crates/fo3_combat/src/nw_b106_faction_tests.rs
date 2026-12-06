
    use super::*;

    fn ent(id: usize, rank: i32) -> Option<FactionEntry> {
        Some(FactionEntry { id, rank, flag34: false, enabled: false, value: 0, value40: 0, flags: 0 })
    }

    #[test]
    fn collect_first_list_skips_negative_rank_and_null() {
        // トレース: rank > -1 の item だけを詰める。
        let first = [ent(10, 0), None, ent(20, -1), ent(30, 5)];
        let mut out = [0usize; 8];
        let mut warns = 0;
        let n = collect_faction_ids(&mut out, 8, &first, &[], &mut |_| warns += 1);
        assert_eq!(n, 2);
        assert_eq!(&out[..2], &[10, 30]);
        assert_eq!(warns, 0);
    }

    #[test]
    fn collect_hits_limit_returns_limit_and_warns() {
        // トレース: count >= limit の瞬間に警告して limit を返す。
        let first = [ent(1, 0), ent(2, 0), ent(3, 0)];
        let mut out = [0usize; 8];
        let mut warned_with = None;
        let n = collect_faction_ids(&mut out, 2, &first, &[], &mut |l| warned_with = Some(l));
        assert_eq!(n, 2);
        assert_eq!(warned_with, Some(2));
    }

    #[test]
    fn collect_second_list_zeroes_on_negative_rank() {
        // トレース: 第2リストで既存 id かつ rank==-1 なら、その位置を 0 にする。
        let first = [ent(10, 0), ent(20, 0)];
        let second = [ent(10, -1), ent(99, 3)];
        let mut out = [0usize; 8];
        let n = collect_faction_ids(&mut out, 8, &first, &second, &mut |_| {});
        assert_eq!(n, 3);
        assert_eq!(&out[..3], &[0, 20, 99]);
    }

    #[test]
    fn collect_second_list_search_finds_last_match() {
        // トレース: index 探索は最後の一致まで続く。
        let first = [ent(10, 0), ent(10, 0)];
        let second = [ent(10, -1)];
        let mut out = [0usize; 8];
        let n = collect_faction_ids(&mut out, 8, &first, &second, &mut |_| {});
        assert_eq!(n, 2);
        assert_eq!(&out[..2], &[10, 0]);
    }

    #[test]
    fn value_sums_skip_nulls() {
        let mut a = ent(1, 0).unwrap();
        a.value = 0xffff_ffff;
        a.value40 = -5;
        let mut b = ent(2, 0).unwrap();
        b.value = 2;
        b.value40 = 7;
        let entries = [Some(a), None, Some(b)];
        assert_eq!(faction_value_sum(&entries), 1);
        assert_eq!(faction_value40_sum(&entries), 2);
    }

    #[test]
    fn presence_and_flag8() {
        let mut a = ent(5, 0).unwrap();
        a.flags = 0x100;
        let entries = [Some(a), ent(6, 0)];
        assert_eq!(faction_presence(&entries, 6), 1);
        assert_eq!(faction_presence(&entries, 7), -1);
        assert!(faction_any_flag8(&entries));
        assert!(!faction_any_flag8(&[ent(6, 0)]));
    }

    #[test]
    fn reaction_same_faction_updates_best() {
        // トレース: 同一派閥は rel(f,f) で best 更新、result もその値。
        let a = [ent(1, 0)];
        let b = [ent(1, 0), ent(2, 0)];
        let (mut flag, mut oa, mut ob) = (0, None, None);
        let r = faction_reaction(&a, &b, &|x, y| if x == y { 30 } else { -50 }, &mut flag, &mut oa, &mut ob);
        assert_eq!(r, 30);
        assert_eq!(flag, 1);
        assert_eq!(oa, Some(1));
        assert_eq!(ob, Some(1));
    }

    #[test]
    fn reaction_worst_only_while_best_untouched() {
        // トレース: best==-100000 の間だけ異派閥の worst を見る。
        let a = [ent(1, 0)];
        let b = [ent(2, 0), ent(3, 0)];
        let (mut flag, mut oa, mut ob) = (0, None, None);
        let r = faction_reaction(&a, &b, &|_x, y| if y == 2 { -10 } else { -90 }, &mut flag, &mut oa, &mut ob);
        // 最初の異派閥で worst=-10、次の -90 は -10 より小さいので更新される。
        assert_eq!(r, -90);
        assert_eq!(ob, Some(3));
        let _ = oa;
    }

    #[test]
    fn merge_reaction_states() {
        let mut s = 0;
        merge_reaction(&mut s, 5);
        assert_eq!(s, 5);
        let mut s = 1;
        merge_reaction(&mut s, 0);
        assert_eq!(s, 1);
        merge_reaction(&mut s, 2);
        assert_eq!(s, 2);
        let mut s = 3;
        merge_reaction(&mut s, 1);
        assert_eq!(s, 3);
        merge_reaction(&mut s, 2);
        assert_eq!(s, 2);
        let mut s = 7;
        merge_reaction(&mut s, 2);
        assert_eq!(s, 7);
    }

    #[test]
    fn reaction_merge_player_shifted_sets_special_unless_both_collected() {
        let mine = [ReactionItem { id: 1, shifted_bit0: true }];
        let mut special = false;
        let r = faction_reaction_merge(&mine, &[], true, false, &mut special, &|_, _| 0);
        assert_eq!(r, 1);
        assert!(special);
        let mut special2 = false;
        let r2 = faction_reaction_merge(&mine, &[], true, true, &mut special2, &|_, _| 0);
        assert_eq!(r2, 1);
        assert!(!special2);
    }

    #[test]
    fn reaction_merge_returns_two_immediately() {
        let mine = [ReactionItem { id: 1, shifted_bit0: false }, ReactionItem { id: 2, shifted_bit0: false }];
        let theirs = [ReactionItem { id: 9, shifted_bit0: false }];
        let mut special = false;
        let r = faction_reaction_merge(&mine, &theirs, false, false, &mut special, &|_, _| 2);
        assert_eq!(r, 2);
    }

    struct RecCache {
        ops: Vec<String>,
    }
    impl IdCache for RecCache {
        fn remove(&mut self, id: usize) {
            self.ops.push(format!("rm{id}"));
        }
        fn set(&mut self, id: usize, v: i8) {
            self.ops.push(format!("set{id}={v}"));
        }
        fn insert_new(&mut self, id: usize, v: i8) {
            self.ops.push(format!("new{id}={v}"));
        }
    }

    #[test]
    fn cache_set_paths() {
        let mut c = RecCache { ops: vec![] };
        faction_cache_set(0, 3, &[0], &mut c, &mut || {});
        assert!(c.ops.is_empty());
        faction_cache_set(5, -1, &[5], &mut c, &mut || {});
        assert_eq!(c.ops, vec!["rm5".to_string()]);
        faction_cache_set(5, 2, &[5], &mut c, &mut || {});
        assert_eq!(c.ops.last().unwrap(), "set5=2");
        faction_cache_set(9, 1, &[5], &mut c, &mut || {});
        assert_eq!(c.ops.last().unwrap(), "new9=1");
    }

    #[test]
    fn adjust_clamps_at_zero() {
        let mut got = None;
        faction_adjust(Some(7), -5, 0, &|_, _| 1, &mut |id, v| got = Some((id, v)));
        assert_eq!(got, Some((7, 0)));
        let mut got2 = None;
        faction_adjust(Some(7), 1, 0, &|_, _| -1, &mut |id, v| got2 = Some((id, v)));
        assert_eq!(got2, None);
        faction_adjust(None, 1, 0, &|_, _| 1, &mut |_, _| panic!("must not be called"));
    }
