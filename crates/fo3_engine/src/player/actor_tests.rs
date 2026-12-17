    use super::*;
    use fo3_nif::NifFile;
    use fo3_render::SkeletonPose;

    #[test]
    fn arms_rotation_faces_camera_forward() {
        for &(yaw, pitch) in &[
            (0.0f32, 0.0f32),
            (1.1, 0.0),
            (0.0, 0.5),
            (-2.3, -0.4),
            (3.0, 1.2),
        ] {
            let q = first_person_arms_rotation(yaw, pitch);
            let model_fwd = q * Vec3::Y;
            let cam_fwd = Vec3::new(
                pitch.cos() * yaw.cos(),
                pitch.cos() * yaw.sin(),
                pitch.sin(),
            );
            assert!(
                (model_fwd - cam_fwd).length() < 1e-4,
                "yaw={} pitch={}: model fwd {:?} != camera fwd {:?}",
                yaw,
                pitch,
                model_fwd,
                cam_fwd
            );
        }
    }

    /// 合成スケルトン (Bip01 -> Camera3rd) を組み立てる。
    fn synthetic_skeleton() -> NifFile {
        use fo3_nif::header::{BSStreamHeader, ExportString};
        use fo3_nif::{Matrix33, NiAVObject, NiNode, NiObjectNET, Vector3};
        let av = |name_index: u32, z: f32| NiAVObject {
            net: NiObjectNET {
                name_index,
                extra_data_list: Vec::new(),
                controller: -1,
            },
            flags: 0,
            translation: Vector3 { x: 0.0, y: 0.0, z },
            rotation: Matrix33 {
                m: [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]],
            },
            scale: 1.0,
            properties: Vec::new(),
            collision_object: -1,
        };
        NifFile {
            header: fo3_nif::NifHeader {
                header_string: String::new(),
                version: 0x1402_0007,
                endian_type: 0,
                user_version: 11,
                num_blocks: 2,
                bs_header: BSStreamHeader {
                    bs_version: 34,
                    author: ExportString { value: String::new() },
                    process_script: None,
                    export_script: ExportString { value: String::new() },
                },
                block_types: Vec::new(),
                block_type_indices: Vec::new(),
                block_sizes: Vec::new(),
                strings: vec!["Bip01".to_string(), "Camera3rd".to_string()],
                groups: Vec::new(),
            },
            blocks: vec![
                fo3_nif::NifBlock::NiNode(NiNode {
                    av: av(0, 0.0),
                    children: vec![1],
                    effects: Vec::new(),
                }),
                fo3_nif::NifBlock::NiNode(NiNode {
                    av: av(1, 118.4),
                    children: Vec::new(),
                    effects: Vec::new(),
                }),
            ],
        }
    }

    #[test]
    fn camera_node_pose_composes_hierarchy_and_pose() {
        use fo3_render::animation::BoneTransformOverride;
        let nif = synthetic_skeleton();
        let root = NiTransform {
            rotation: Mat3::IDENTITY,
            translation: Vec3::new(100.0, 200.0, 300.0),
            scale: 1.0,
        };
        // バインドポーズ: ノードのローカル Z がそのままワールドへ出る
        let pose = camera_node_pose(&nif, &SkeletonPose::default(), &root, "Camera3rd")
            .expect("Camera3rd が見つかること");
        assert!((pose.world_position - Vec3::new(100.0, 200.0, 418.4)).length() < 1e-4);
        // ポーズ上書き (並進チャンネル) が合成へ反映されること
        let mut posed = SkeletonPose::default();
        posed.overrides.insert(
            "Camera3rd".to_string(),
            BoneTransformOverride {
                translation: Some(Vec3::new(0.0, 0.0, 50.0)),
                rotation: None,
                scale: None,
            },
        );
        let pose2 = camera_node_pose(&nif, &posed, &root, "Camera3rd").expect("Camera3rd");
        assert!((pose2.world_position - Vec3::new(100.0, 200.0, 350.0)).length() < 1e-4);
        // 存在しないノードは None
        assert!(camera_node_pose(&nif, &SkeletonPose::default(), &root, "Camera1st").is_none());
    }

    #[test]
    fn remap_index_shifts_and_drops() {
        // アクター 3 が除去された: 24 -> 23, 25 -> 24
        assert_eq!(remap_index(24, &[3]), Some(23));
        assert_eq!(remap_index(25, &[3]), Some(24));
        assert_eq!(remap_index(3, &[3]), None);
        assert_eq!(remap_index(2, &[3]), Some(2));
        // メッシュ 100, 105 が除去された
        assert_eq!(remap_index(110, &[100, 105]), Some(108));
        assert_eq!(remap_index(100, &[100, 105]), None);
        assert_eq!(remap_index(120, &[100, 105]), Some(118));
    }
