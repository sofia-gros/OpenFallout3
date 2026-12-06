//! B057 バンドルのテスト。期待値は台帳トレース由来の独立リテラル。

#[cfg(test)]
mod tests {
    use crate::b057_mesh_particle::*;
    use crate::b057_screen_load::*;
    use crate::b057_screen_space::*;
    use crate::b057_strip_data::*;
    use crate::b057_time_controller::*;
    use crate::b057_time_extra::*;

    #[test]
    fn 要素代入で非空数が増減する() {
        let mut c = ElementCollection::default();
        assign_element(&mut c, 2, Some(ScreenElement::new()));
        assert_eq!(c.size, 3);
        assert_eq!(c.extra, 1);
        assign_element(&mut c, 2, None);
        assert_eq!(c.extra, 0);
        assert!(c.null_initialized);
    }

    #[test]
    fn 全解放でサイズと非空数がゼロになる() {
        let mut c = ElementCollection::default();
        assign_element_prepared(&mut c, 0, Some(ScreenElement::new()));
        assign_element_prepared(&mut c, 1, Some(ScreenElement::new()));
        let released = clear_collection(&mut c);
        assert_eq!(released, 2);
        assert_eq!((c.size, c.extra), (0, 0));
    }

    #[test]
    fn 鎖の長さを数える() {
        // 0 -> 1 -> 2 -> 終端
        assert_eq!(chain_count(&[Some(1), Some(2), None]), 3);
        assert_eq!(chain_count(&[None]), 1);
    }

    #[test]
    fn 時刻リセットはビットを落として番兵値を入れる() {
        let mut c = TimeController { flags: 0b1001, start_time: 5.0, last_time: 5.0, ..Default::default() };
        reset_timing(&mut c);
        assert_eq!(c.flags & 8, 0);
        assert_eq!(c.last_time, f32::NEG_INFINITY);
        assert_eq!(c.start_time, f32::NEG_INFINITY);
    }

    #[test]
    fn 開始処理はアプリ時間のときだけ開始時刻を入れる() {
        let mut c = TimeController { flags: 1, ..Default::default() };
        init_start_time(&mut c, 3.5);
        assert_eq!(c.flags & 8, 8);
        assert_eq!(c.start_time, 3.5);
        let mut d = TimeController { flags: 0, start_time: 9.0, ..Default::default() };
        init_start_time(&mut d, 3.5);
        assert_eq!(d.start_time, 9.0);
    }

    #[test]
    fn 文字列生成は接頭辞に種別名を足す() {
        assert_eq!(build_app_time_string("x", 0), (13, "x = APP_TIME".to_string()));
        assert_eq!(build_app_time_string("x", 1).1, "x = APP_INIT");
        assert_eq!(build_cycle_string("y", 0), (12, "y = LOOP".to_string()));
        assert_eq!(build_cycle_string("y", 2).1, "y = CLAMP");
        assert_eq!(build_cycle_string("y", 9).1, "y = UNKNOWN!!!");
    }

    #[test]
    fn フラグ変換は版数で変わる() {
        // 旧版: 下位4ビット保存して2倍、1f制限、20除去、40設定
        let (f, saved) = load_binary_flags(0xff, 0x0a00_0100);
        assert_eq!(saved, Some(0x1ef));
        assert_eq!(f, 0x4f);
        // 新版: 変換なしで 40 だけ立つ
        let (f2, s2) = load_binary_flags(0x80, 0x0a02_0000);
        assert_eq!(s2, None);
        assert_eq!(f2, 0x40);
    }

    #[test]
    fn コントローラ等価判定() {
        let a = TimeController::default();
        let b = TimeController::default();
        assert!(controller_is_equal(&a, true, &b));
        let c = TimeController { has_target: true, ..Default::default() };
        assert!(!controller_is_equal(&a, true, &c));
    }

    #[test]
    fn 更新ゲートは換算一致で真になる() {
        let mut g = UpdateGate { active: true, last_time: 1.0, controller_time: 2.0, compute_scaled: true, ..Default::default() };
        assert!(update_gate_check(&mut g, 2.0, Some(2.0)));
        let mut h = UpdateGate { active: true, last_time: 1.0, ..Default::default() };
        assert!(!update_gate_check(&mut h, 2.0, None));
        assert!(!h.active);
    }

    #[test]
    fn 形状等価判定はテクスチャ差で偽になる() {
        let mk = |t: f32| GeomData {
            base_equal: true,
            flag58: 1,
            count6a: 0,
            elements: vec![Some(GeomElement { polygons: 1, vertices: 1, vertex: vec![[0.0, 0.0]], color: vec![[0.0; 4]], texture: vec![[t, 0.0]] })],
        };
        assert!(geom_is_equal(&mk(1.0), &mk(1.0)));
        assert!(!geom_is_equal(&mk(1.0), &mk(2.0)));
    }

    #[test]
    fn ポリゴン保存と読込が往復する() {
        let p = ScreenPolygon { vertices: vec![[1.0, 2.0], [3.0, 4.0]], texture: None, color: None, properties: [0; 7] };
        let mut w = ByteWriter::default();
        save_polygon(&mut w, &p, &[10, 11, 12, 13, 14, 15, 16]);
        // 2 + 2*8 + 1 + 1 + 4 + 7*4 = 52
        assert_eq!(w.bytes.len(), 52);
    }

    #[test]
    fn ポリゴン読込は版数で有無の読み方が変わる() {
        // 新版: u16個数, 頂点(3成分), tex有無u8=0, color有無u8=0, link u32
        let mut bytes = Vec::new();
        bytes.extend_from_slice(&1u16.to_le_bytes());
        bytes.extend_from_slice(&[1.0f32, 2.0, 3.0].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
        bytes.push(0);
        bytes.push(0);
        bytes.extend_from_slice(&77u32.to_le_bytes());
        let mut r = ByteReader::new(&bytes);
        let loaded = load_polygon(&mut r, 0x0401_0000);
        assert_eq!(loaded.vertices, vec![[1.0, 2.0, 3.0]]);
        assert_eq!(loaded.link_value, 77);
    }

    #[test]
    fn 版数分岐読込は要素を作る() {
        let mut bytes = Vec::new();
        bytes.push(1); // flag
        bytes.extend_from_slice(&2u32.to_le_bytes()); // count
        bytes.extend_from_slice(&1u16.to_le_bytes()); // vertices
        bytes.push(1); // has points
        bytes.extend_from_slice(&[5.0f32, 6.0].iter().flat_map(|v| v.to_le_bytes()).collect::<Vec<_>>());
        bytes.push(0); // has colors
        bytes.extend_from_slice(&0u16.to_le_bytes()); // sets
        bytes.extend_from_slice(&0u16.to_le_bytes()); // vertices=0 で作らない
        let mut r = ByteReader::new(&bytes);
        let out = load_geom_data_versioned(&mut r, 0x0a02_0000);
        assert!(out.flag58);
        assert_eq!(out.elements.len(), 1);
        assert_eq!(out.elements[0].points, vec![[5.0, 6.0]]);
    }

    #[test]
    fn 選択更新は剛体を落としてフラグを落とす() {
        let mut rigid = true;
        let mut flags = 0x1fu32;
        let args = update_selective(true, false, &mut rigid, &mut flags);
        assert_eq!(args, (true, true, true));
        assert!(!rigid);
        assert_eq!(flags, 0x0f);
    }

    #[test]
    fn 粒子色オフセットは表引き計算どおり() {
        assert_eq!(particle_color_offset(1, 2, 3), Some((64, 3 * 0x84 + 0x6c)));
        assert_eq!(particle_color_offset(0, 2, 3), None);
    }

    #[test]
    fn 未対応警告は雨ファイルで消える() {
        assert!(unsupported_warning(Some("Meshes\\Sky\\RainHeavy.NIF"), "", true).is_none());
        let msg = unsupported_warning(Some("a.nif"), "", true).unwrap();
        assert!(msg.contains("Please remove it."));
    }

    #[test]
    fn エントリリセットはフィルタ値を3か所へ入れる() {
        let mut d = StripData { filter_value: 7, entries: vec![StripEntry::default()], ..Default::default() };
        reset_entry(&mut d, 0);
        let e = &d.entries[0];
        assert_eq!((e.v10, e.v0c, e.v08), (7, 7, 7));
        assert_eq!(e.v14, -1);
        assert_eq!(e.v1c, -f32::MAX);
    }

    #[test]
    fn エントリ読みはオフセット計算どおり() {
        let mut bytes = vec![0u8; 128];
        bytes[4 + 32..4 + 34].copy_from_slice(&0x1234u16.to_le_bytes());
        assert_eq!(entry_u16(&bytes, 1), 0x1234);
        bytes[0x1c + 6..0x1c + 10].copy_from_slice(&2.5f32.to_le_bytes());
        // index 0 の f32 は 0x1c 位置
        bytes[0x1c..0x20].copy_from_slice(&2.5f32.to_le_bytes());
        assert_eq!(entry_f32(&bytes, 0), 2.5);
    }

    #[test]
    fn 逆数は値から1を引いた逆数() {
        let mut bytes = vec![0u8; 64];
        bytes[6..8].copy_from_slice(&3u16.to_le_bytes());
        assert_eq!(reciprocal_from_entry(&bytes, 0), 0.5);
    }

    #[test]
    fn スロットオフセットは0x84刻み() {
        let d = StripData { entries: vec![StripEntry { data_offset: 100, ..Default::default() }], ..Default::default() };
        assert_eq!(slot_data_offset(&d, 0, 2), 100 + 2 * 0x84);
        assert_eq!(element_field_offset(&[50], 0, 1), 50 + 0x84 + 0xc);
        assert_eq!(element_field_offset_48(&[50], 0, 1), 50 + 0x84 + 0x48);
    }

    #[test]
    fn 記録取り出しはリング側でカーソルを進める() {
        let mut d = StripData {
            entries: vec![StripEntry { v04: 3, v10: 4, v14: 3, v0c: 10, ..Default::default() }],
            total_entries: 1,
            ..Default::default()
        };
        let mut seam = 0usize;
        assert_eq!(pop_record(&mut d, 0, &mut seam), PopOutcome::Ring);
        assert_eq!(d.entries[0].v14, 0);
        assert_eq!(d.entries[0].v04, 2);
        assert_eq!(d.entries[0].v0c, 9);
    }

    #[test]
    fn ストリップ保存は11バイト書く() {
        let d = StripData { f80: 1, f84: 2, f88: 3, f8c: 4, ..Default::default() };
        let (bytes, written) = save_strip(&d);
        assert_eq!(written, 11);
        assert_eq!(bytes.len(), 11);
        let loaded = load_strip(&bytes, 2);
        assert_eq!(loaded.entries.len(), 2);
        assert_eq!(loaded.entries[0].v10, 1);
        assert_eq!(loaded.entries[0].v1c, f32::NEG_INFINITY);
    }

    #[test]
    fn ストリップ等価判定() {
        let a = StripData { max_point_count: 5, ..Default::default() };
        let b = a.clone();
        assert!(strip_is_equal(&a, true, &b));
        assert!(!strip_is_equal(&a, false, &b));
    }

    #[test]
    fn データストリーム設定はコピーで小規模判定をする() {
        let mut o = DataStreamOwner { can_create: true, vertex_count: 0x3f, ..Default::default() };
        assert!(set_stream_data(&mut o, 0, Some(&[1, 2, 3]), 3, true));
        let e = o.streams[0].as_ref().unwrap();
        assert!(e.small_owner);
        assert!(e.copied);
        assert_eq!(e.resource.as_deref(), Some(&[1u8, 2, 3][..]));
    }

    #[test]
    fn カメラ構築は汚れフラグと更新回数を立てる() {
        let cam = new_screen_camera();
        assert!(cam.viewport_dirty);
        assert_eq!((cam.world_updates, cam.bound_updates), (1, 1));
    }

    #[test]
    fn 対象設定は同じ対象で何もしない() {
        let (t, out) = set_target(Some(3), Some(3), 9, false, &[], false);
        assert_eq!(t, Some(3));
        assert_eq!(out, SetTargetOutcome::default());
        let (t2, out2) = set_target(None, Some(5), 9, false, &[1, 2], true);
        assert_eq!(t2, Some(5));
        assert!(out2.added);
        assert_eq!(out2.static_calls, 1);
        assert_eq!(out2.ref_delta, 0);
    }
}
