//! B101 下書きのトレース由来リテラル期待値テスト。
//! 下書き最大化モード: ここでの通過は PASS 自己認証ではない (検証は後段フェーズ)。

#[cfg(test)]
mod tests {
    use crate::b101_coll::*;
    use crate::b101_coll2::*;
    use crate::b101_coll3::*;
    use crate::b101_model::*;
    use crate::b101_pack::*;
    use crate::b101_reader2::*;
    use crate::b101_sweep::*;
    use crate::b101_xml::detect_format;
    use crate::b101_xml2::*;
    use crate::b101_xml3::*;

    #[test]
    fn table_probe_zero_and_walk() {
        assert_eq!(table_probe(0, 3, &[1]), 0);
        // a=40: idx=10, 10%3=1 -> idx=9; table[9]=-1 -> idx=6; table[6]=5 -> 6+3=9
        let mut t = vec![0; 16];
        t[9] = -1;
        t[6] = 5;
        assert_eq!(table_probe(40, 3, &t), 9);
    }

    #[test]
    fn contents_version_branches() {
        let h = PackfileHeader { contents_version: "Havok-5".into(), file_version: 9 };
        assert_eq!(contents_version(&h, "v1", "v2"), Some("Havok-5"));
        let h2 = PackfileHeader { contents_version: "\u{ff}abc".into(), file_version: 1 };
        // 先頭バイトが 0xff のケースはバイト列で作る
        let mut h3 = PackfileHeader { contents_version: String::new(), file_version: 2 };
        h3.contents_version = unsafe { String::from_utf8_unchecked(vec![0xff, b'x']) };
        assert_eq!(contents_version(&h3, "v1", "v2"), Some("v2"));
        let _ = h2;
    }

    #[test]
    fn angle_wrap_cases() {
        assert_eq!(angle_wrap(-1.0, 0.5), 1.5);
        assert_eq!(angle_wrap(1.0, 0.5), 0.5);
        assert_eq!(angle_wrap(1.0, -0.5), 4.5);
        assert_eq!(angle_wrap(0.0, 0.0), 4.0);
    }

    #[test]
    fn base64_literals() {
        let mut out = String::new();
        assert_eq!(base64_encode(b"Man", &mut || true, &mut out), 0);
        assert_eq!(out, "TWFu");
        let mut out2 = String::new();
        base64_encode(b"Ma", &mut || true, &mut out2);
        assert_eq!(out2, "TWE=");
        let mut out3 = String::new();
        base64_encode(b"M", &mut || true, &mut out3);
        assert_eq!(out3, "TQ==");
        let mut out4 = String::new();
        assert_eq!(base64_encode(b"", &mut || true, &mut out4), 0);
        assert_eq!(out4, "");
    }

    #[test]
    fn xml_escape_literals() {
        let mut out = String::new();
        xml_escape(&[Some("a<b>&\"'\""), None], &mut out);
        assert_eq!(out, "a&lt;b&gt;&amp;&quot;&apos;&quot;&#9216;");
        let mut out2 = String::new();
        xml_escape(&[Some("x\u{1}y")], &mut out2);
        assert_eq!(out2, "x&#1;y");
    }

    #[test]
    fn search_and_grid() {
        assert_eq!(search_record(&["aa", "bb", "cc"], "bb"), 1);
        assert_eq!(search_record(&["aa"], "zz"), -1);
        assert_eq!(grid_get(2, 3, &mut |x, y| Some(x + y)), Some(5));
        assert_eq!(grid_get(-1, 3, &mut |x, y| Some(x + y)), None);
    }

    #[test]
    fn class_name_custom() {
        assert_eq!(class_name_is_custom("hkClass"), 0);
        assert_eq!(class_name_is_custom("hkClassEnumItem"), 0);
        assert_eq!(class_name_is_custom("myClass"), 1);
    }

    #[test]
    fn name_table_prefix() {
        assert!(name_in_table(&["hk", "zz"], "hkobject"));
        assert!(!name_in_table(&["hk"], "other"));
        assert!(!name_in_table(&[], "hk"));
    }

    #[test]
    fn section_offsets_fix() {
        let mut s = vec![SectionHeader { end_offset: 0, imports_offset: 7, exports_offset: 0 }];
        fix_section_offsets(&mut s);
        assert_eq!(s[0].end_offset, 7);
        assert_eq!(s[0].exports_offset, 7);
    }

    #[test]
    fn action_and_collection() {
        let a = action_new(2.5, 9);
        assert_eq!(a.scale, V4::new(1.0, 1.0, 1.0, 1.0));
        assert_eq!(a.kind, 6);
        assert_eq!(a.strength, 2.5);
        let mut parts = vec![Part { material_type: 0 }, Part { material_type: 3 }];
        assert_eq!(collection_finish(&mut parts, true), 0x16);
        assert_eq!(parts[0].material_type, 1);
        assert_eq!(parts[1].material_type, 3);
    }

    #[test]
    fn push_element_zero_fill() {
        let mut arr: HkArr<Elem56> = HkArr::default();
        arr.set_capacity(4);
        push_element(&mut arr, &Elem56 { unk20: 0, unk28: 0, unk30: 0 }, 77);
        assert_eq!(arr.data[0].unk20, 77);
        assert_eq!(arr.data[0].unk28, 77);
        assert_eq!(arr.data[0].unk30, 1);
    }

    #[test]
    fn remove_value_swap() {
        let mut data = vec![10, 20, 30];
        let mut freed = 0;
        remove_value(&mut data, 10, &mut |v| freed = v);
        assert_eq!(data, vec![30, 20]);
        assert_eq!(freed, 10);
    }

    #[test]
    fn compact_zero_w_and_bounds() {
        let mut arr: HkArr<V4> = HkArr::default();
        arr.data = vec![V4::new(1.0, 2.0, 3.0, 0.0), V4::new(4.0, 5.0, 6.0, 1.0), V4::new(7.0, 8.0, 9.0, 0.0)];
        compact_zero_w(&mut arr);
        assert_eq!(arr.data.len(), 2);
        assert_eq!(arr.data[1].x, 7.0);
        let pts = vec![V4::new(1.0, 5.0, -2.0, 0.0), V4::new(-3.0, 2.0, 4.0, 0.0)];
        let mut b = (V4::default(), V4::default());
        compute_bounds(&pts, &mut b);
        assert_eq!(b.0, V4::new(-3.0, 2.0, -2.0, 0.0));
        assert_eq!(b.1, V4::new(1.0, 5.0, 4.0, 0.0));
    }

    #[test]
    fn identity_and_offset() {
        assert_eq!(identity_i32(-42), -42);
        assert_eq!(offset_0x20(), 0x20);
        assert_eq!(outer_get_inner14(123), 123);
    }

    #[test]
    fn copy_eight_and_nine() {
        let e = EightFields { first: 1, second: 2, third: 3, fourth: 4, fifth: 5, sixth: 6, seventh: 7, eighth: 8 };
        assert_eq!(copy_eight(&e), e);
        let mut dst = [0; 9];
        copy_nine(&[1, 2, 3, 4, 5, 6, 7, 8, 9], &mut dst);
        assert_eq!(dst, [1, 2, 3, 4, 5, 6, 7, 8, 9]);
    }

    #[test]
    fn parse_versions_cases() {
        let mut cv = 0;
        let mut contents = String::new();
        assert_eq!(parse_versions(Some("3"), None, &mut |s| s.parse().unwrap(), &mut cv, &mut contents), 0);
        assert_eq!(cv, 3);
        assert_eq!(contents, "Havok-3.1.0");
        assert_eq!(parse_versions(Some("9"), None, &mut |s| s.parse().unwrap(), &mut cv, &mut contents), 1);
        assert_eq!(parse_versions(None, None, &mut |s| s.parse().unwrap(), &mut cv, &mut contents), 0);
        assert_eq!(contents, "Havok-3.0.0");
    }

    #[test]
    fn detect_format_cases() {
        assert_eq!(detect_format(&[0x12, 0x34, 0x00], [0x12, 0x34]), 2);
        assert_eq!(detect_format(b"  <hkpackfile>", [0, 0]), 3);
        assert_eq!(detect_format(b"binarydata", [0, 0]), 1);
        assert_eq!(detect_format(&[1], [0, 0]), 0);
    }

    #[test]
    fn tag_ring_marks() {
        // 2 ノードのリング: 0 ->(w04) 1 -> 0, w02 は相互
        let mut nodes = vec![
            LinkNode { w02: 1, w04: 1, w06: 0 },
            LinkNode { w02: 0, w04: 0, w06: 0 },
        ];
        assert!(tag_ring(&mut nodes, 0, 1));
        assert_eq!(nodes[0].w06, 1);
        assert_eq!(nodes[1].w06, 1);
    }

    #[test]
    fn merge_entries_remap() {
        let src = vec![
            MeshEntry { ty: 1, u2: 0, u4: 0 },
            MeshEntry { ty: 9, u2: 0, u4: 0 },
            MeshEntry { ty: 2, u2: 0, u4: 2 },
        ];
        let mut dst = Vec::new();
        let mut remap = Vec::new();
        merge_entries(&src, &mut dst, &mut remap);
        assert_eq!(remap, vec![0, 0xffff, 1]);
        assert_eq!(dst.len(), 2);
        assert_eq!(dst[1].u4, 1);
    }

    #[test]
    fn read_token_word() {
        let chars: Vec<i32> = "hello world".chars().map(|c| c as i32).collect();
        assert_eq!(read_token(&chars), "hello");
    }

    #[test]
    fn reorder_and_forward() {
        assert_eq!(crate::b101_xml::reorder_call(1, 2, 3, 4, &mut |a, b, c| a * 100 + b * 10 + c), 142);
        assert_eq!(forward_virtual(5, &mut |a, b| a + b), 5);
    }
}
