
    use super::*;

    #[test]
    fn size_base_only() {
        // トレース: base + 7 + 2 (list2 分の固定 2) が最小構成。
        let total = actor_save_size(0, 100, false, 0, &[], &[], 0, false, &mut |_| {});
        assert_eq!(total, 109);
    }

    #[test]
    fn size_all_version_bands() {
        // version>=123 で全バンド: +6(圧縮)+7+2+4+4+5+4+4+10+1+1 = 48。
        let total = actor_save_size(0, 0, true, 123, &[], &[], 0, false, &mut |_| {});
        assert_eq!(total, 48);
    }

    #[test]
    fn size_flag_branches() {
        // flags&0x400 で +1、flags&0x80000 で +2 と value あり要素ごと +8。
        let l1 = [Some(RefPair { value_id: Some(1), head_value: 0, form_id: None }), None, Some(RefPair { value_id: None, head_value: 0, form_id: None })];
        let total = actor_save_size(0x400 | 0x80000, 0, false, 0, &l1, &[], 0, false, &mut |_| {});
        assert_eq!(total, 7 + 1 + 2 + 8 + 2);
    }

    #[test]
    fn size_list2_counts_items_times_8() {
        // list2 は item のあるノード数を数えて *8。
        let l2 = [Some(RefPair::default()), None, Some(RefPair::default()), Some(RefPair::default())];
        let total = actor_save_size(0, 0, false, 0, &[], &l2, 0, false, &mut |_| {});
        // sentinel 解釈: list2 は原典でも通常走査 (break 条件なし) のため全ノード対象。
        // ただし本関数の list2 走査は None も数えない: item のある 3 件 * 8。
        assert_eq!(total, 7 + 2 + 24);
    }

    #[test]
    fn size_extra_only_with_flag_and_version() {
        let with = actor_save_size(0x800000, 0, false, 68, &[], &[], 11, false, &mut |_| {});
        assert_eq!(with, 7 + 2 + 4 + 4 + 11);
        let without = actor_save_size(0, 0, false, 68, &[], &[], 11, false, &mut |_| {});
        assert_eq!(without, 7 + 2 + 4 + 4);
    }

    #[test]
    fn size_debug_hook_gets_delta() {
        let mut delta = None;
        let total = actor_save_size(0, 40, false, 0, &[], &[], 0, true, &mut |d| delta = Some(d));
        assert_eq!(total, 49);
        assert_eq!(delta, Some(9));
    }

    struct RecIo {
        log: Vec<String>,
        pos: usize,
        version: u32,
        compression: bool,
    }
    impl SaveIo for RecIo {
        fn raw(&mut self, bytes: &[u8]) {
            self.log.push(format!("raw{}", bytes.len()));
            self.pos += bytes.len();
        }
        fn form_id(&mut self, id: u32) {
            self.log.push(format!("form{id}"));
            self.pos += 4;
        }
        fn stream(&mut self, bytes: &[u8]) {
            self.log.push(format!("str{}", bytes.len()));
            self.pos += bytes.len();
        }
        fn stream_form(&mut self, id: u32) {
            self.log.push(format!("sform{id}"));
            self.pos += 4;
        }
        fn pos(&self) -> usize {
            self.pos
        }
        fn compression_on(&self) -> bool {
            self.compression
        }
        fn version(&self) -> u32 {
            self.version
        }
        fn debug_on(&self) -> bool {
            false
        }
    }

    #[test]
    fn write_order_version0() {
        // トレース順: raw(108,4) raw(118,1) raw(119,1) raw(b4,1)、
        // 次に list2 の件数 stream(2) が常時出る。
        let body = vec![0u8; 0x200];
        let f = ActorSaveFields { body: &body, packed_flag: 0, list1: &[], list2: &[], form_b8: None, form_13c: None, form_68: None };
        let mut io = RecIo { log: vec![], pos: 0, version: 0, compression: false };
        let r = actor_save_write(&mut io, 0, &f, &mut |_| {}, &mut || {}, &mut || {});
        assert_eq!(r, None);
        assert_eq!(io.log, vec!["raw4", "raw1", "raw1", "raw1", "str2"]);
    }

    #[test]
    fn write_compression_chunk_size() {
        // 圧縮時: stream(4)=BLOB の後に chunk 位置が取られ、最後に
        // (end-chunk) が u16 で返る。ここでは書き出し総量から計算する。
        let body = vec![0u8; 0x200];
        let f = ActorSaveFields { body: &body, packed_flag: 0, list1: &[], list2: &[], form_b8: None, form_13c: None, form_68: None };
        let mut io = RecIo { log: vec![], pos: 0, version: 0, compression: true };
        let r = actor_save_write(&mut io, 0, &f, &mut |_| {}, &mut || {}, &mut || {});
        // chunk 位置 = 4 (BLOB の直後)、end = 4+2+4+1+1+1+2 = 15 → 11。
        assert_eq!(r, Some(11));
        assert_eq!(io.log[0], "str4");
        assert_eq!(io.log[1], "str2");
    }
