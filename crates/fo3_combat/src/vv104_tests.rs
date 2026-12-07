//! VV-104 判別テスト: RA-111 MISMATCH 8行の修正を正典形で固定する。

#[cfg(test)]
mod tests_vv104_objects {
    use crate::vv103_objects::*;

    #[test]
    fn create_notify_receiver_is_source() {
        // 正典: 通知は生成元への呼出。順序は 生成→コピー→通知。
        // 生成物が通知の受け手になる旧形の署名では表現できない
        use std::cell::RefCell;
        let log = RefCell::new(Vec::new());
        let mut create = || {
            log.borrow_mut().push("create");
            5i32
        };
        let mut copy = |object: &mut i32, value: i32| {
            log.borrow_mut().push("copy");
            *object = value;
        };
        let mut notify = |value: i32| {
            log.borrow_mut().push("notify");
            assert_eq!(value, 42);
        };
        let object = create_and_notify(&mut create, &mut copy, &mut notify, 42);
        assert_eq!(object, 42);
        assert_eq!(*log.borrow(), vec!["create", "copy", "notify"]);
    }

    #[test]
    fn tree_collision_height_is_float() {
        // height は float: 10.5 * 0.5 = 5.25 (int 型の旧形では表現不可)
        let mut state = TreeCollisionState { state: 0, shape: None, radius: 100.0, height: 10.5 };
        let mut prep = |events: &mut Vec<&'static str>, flag: bool| {
            events.push("prep-a");
            events.push("prep-b");
            if flag {
                events.push("prep-c");
            }
        };
        let mut locate = |_: &str| None;
        let mut make = |r: f32, h: f32| {
            assert_eq!(r, 100.0);
            assert_eq!(h, 5.25);
            78
        };
        let mut events = Vec::new();
        setup_tree_collision(&mut state, true, "tree.nif", "pre:", ".hkt", 0.5, &mut prep, true, &mut locate, &mut make, &mut events);
        assert_eq!(state.shape, Some(78));
    }
}

#[cfg(test)]
mod tests_vv104_apply {
    use crate::vv103_apply::*;

    fn part(item: Option<&str>) -> FacePartInput {
        FacePartInput {
            has_model_entry: true, has_texture_entry: true, node_found: true,
            has_source: true, model: Some(1), property_type: Some(7),
            texture_kind: 5, material_map_empty: true,
            item_path: item.map(|s| s.to_string()), full_name: "full.dds".into(),
        }
    }

    fn input(parts: Vec<FacePartInput>) -> FaceApplyInput {
        FaceApplyInput {
            has_ref: true, has_data: true, percent: -1, mode: 0,
            has_base_array: false, base_enabled: true,
            base_textures: vec![None; 8],
            parts, children: vec![], packed_color: 0,
            name1: "a".into(), name2: "b".into(), name3: "c".into(), name4: "d".into(),
            texture_prefix: "tex\\".into(), default_texture: 99,
        }
    }

    #[test]
    fn texture_path_carries_over_iterations() {
        // 正典: テクスチャパスはループ外保持。項目パスが無い反復でも
        // 前回のパスで読み込む (旧形の反復ごと初期化では落ちる)。
        // 併せて末尾 2 呼出と、マップ 1 の代替値 (専用関数の戻り)、
        // 追加テクスチャの null 時呼出も固定する
        let mut parts: Vec<FacePartInput> = (0..8).map(|_| part(None)).collect();
        parts[0] = part(Some("first.dds"));
        parts[1] = part(None);
        for p in parts.iter_mut().skip(2) {
            p.has_model_entry = false;
        }
        let input = input(parts);
        let mut events = Vec::new();
        let mut detail = |_: i32, _: i8, _: &str| None;
        let mut convert = |s: &str| s.to_string();
        let mut find = |_: &str| Some("extra.dds".to_string());
        let mut load = |path: &str| if path == "extra.dds" { None } else { Some(3u32) };
        let mut alpha = |_: u32| None;
        let mut dmap = || 77u32;
        apply_facegen_textures(&input, &mut detail, &mut convert, &mut find, &mut load, &mut alpha, &mut dmap, &mut events);
        let loads: Vec<&ApplyEvent> = events.iter().filter(|e| matches!(e, ApplyEvent::LoadTexture(p, 1, 1) if p == "tex\\first.dds")).collect();
        assert_eq!(loads.len(), 2);
        assert!(events.contains(&ApplyEvent::SetMap(1, 77)));
        assert!(events.contains(&ApplyEvent::SetTexture(2, 0)));
        assert_eq!(events[events.len() - 2], ApplyEvent::RefreshRoot);
        assert_eq!(events[events.len() - 1], ApplyEvent::ApplyRootState);
    }

    fn mesh_part(i: usize) -> FaceMeshPart {
        FaceMeshPart {
            mesh_name: Some(format!("m{i}.nif")), texture_name: Some(format!("t{i}.dds")),
            part_name: format!("part{i}"), geometry: Some(10 + i as u32),
            tex_ref: Some(50), geometry_has_child: false, property3_type: Some(7),
            has_property0: true, has_material: false, flagged_flags: 0, has_flagged: false,
        }
    }

    #[test]
    fn face_mesh_branches_and_retention() {
        // パーツ 5 の形状取得失敗で face_model が保持され、case の無い
        // パーツ 6 でも前回モデルで処理が進む (旧形では 6 は無処理)
        let mut parts: Vec<FaceMeshPart> = (0..8).map(mesh_part).collect();
        parts[5].geometry = None;
        parts[3].has_property0 = false;
        parts[0].has_material = true;
        parts[2].tex_ref = None;
        let mut load_flags = Vec::new();
        let mut load = |_: &str, _: Option<&str>, flag: bool| {
            load_flags.push(flag);
            Some(9u32)
        };
        let fmt = |s: &str| s.to_string();
        let mut lod = |s: &str| s.to_string();
        let mut exists = |_: &str| false;
        let mut egt = |_: &str| None;
        let mut events = Vec::new();
        let ok = build_face_mesh(&parts, false, false, false, false, false, false, false,
            &[None, Some("late.nif".into())], "extra_name", &fmt, &fmt, &mut lod, &mut exists, &mut egt, &mut load, &mut events);
        assert!(ok);
        // 形状名設定は専用イベント (パーツ 6 分も含む)
        assert!(events.contains(&ApplyEvent::SetName("part0".to_string())));
        assert!(events.contains(&ApplyEvent::SetName("part6".to_string())));
        // tex_ref がある場合のみ SetTexture(0, tex_ref)。パーツ 2 は無し
        assert!(events.contains(&ApplyEvent::SetTexture(0, 50)));
        assert!(!events.iter().any(|e| matches!(e, ApplyEvent::SetMap(0, _))));
        // パーツ 3: プロパティ 0 が無いので除去なし・追加のみ。
        // パーツ 4: あるので除去→追加
        assert!(!events.contains(&ApplyEvent::RemoveProperty0(13)));
        assert!(events.contains(&ApplyEvent::AddProperty0(13)));
        assert!(events.contains(&ApplyEvent::RemoveProperty0(14)));
        assert!(events.contains(&ApplyEvent::AddProperty0(14)));
        // パーツ 0 は既存マテリアルへ名前設定、パーツ 1 は生成分岐
        assert!(events.contains(&ApplyEvent::NameMaterial(10)));
        assert!(events.contains(&ApplyEvent::CreateMaterial(11)));
        // 追加パーツ列は先頭の None で終了し late.nif は読み込まれない
        assert_eq!(load_flags.len(), 6);
        assert!(load_flags.iter().all(|f| !f));
    }

    #[test]
    fn face_mesh_extra_parts_calls() {
        // 追加パーツ: 末尾引数 true で読み込み、取付→登録→名前設定
        let parts: Vec<FaceMeshPart> = (0..8).map(mesh_part).collect();
        let mut load_flags = Vec::new();
        let mut load = |_: &str, _: Option<&str>, flag: bool| {
            load_flags.push(flag);
            Some(9u32)
        };
        let fmt = |s: &str| s.to_string();
        let mut lod = |s: &str| s.to_string();
        let mut exists = |_: &str| false;
        let mut egt = |_: &str| None;
        let mut events = Vec::new();
        build_face_mesh(&parts, false, false, false, false, false, false, false,
            &[Some("x.nif".into())], "extra_name", &fmt, &fmt, &mut lod, &mut exists, &mut egt, &mut load, &mut events);
        assert_eq!(load_flags.len(), 7);
        assert!(load_flags[6]);
        let pos = events.iter().position(|e| *e == ApplyEvent::RegisterGeometry(9)).expect("register");
        assert_eq!(events[pos - 1], ApplyEvent::ApplyNode(9, 0, 1));
        assert_eq!(events[pos + 1], ApplyEvent::SetName("extra_name".to_string()));
    }
}
