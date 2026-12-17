    use super::*;

    #[test]
    fn test_player_camera_first_person_eye_and_vectors() {
        let mut cam = PlayerCamera::new(16.0 / 9.0);
        let player_pos = Vec3::new(100.0, 200.0, 50.0);

        cam.update(player_pos, None);

        // 一人称のカメラ位置は player_pos.z + F_1ST_PERSON_CAMERA_HEIGHT
        assert_eq!(
            cam.current_eye,
            Vec3::new(100.0, 200.0, 50.0 + F_1ST_PERSON_CAMERA_HEIGHT)
        );

        // 初期 yaw = -PI/2, pitch = 0 -> 前方ベクトルは -Y 方向
        let fwd = cam.forward_vector();
        assert!((fwd.x).abs() < 1e-4);
        assert!((fwd.y - (-1.0)).abs() < 1e-4);
        assert!((fwd.z).abs() < 1e-4);

        let vm = cam.view_matrix(player_pos);
        assert!(vm.is_finite());
        let pm = cam.projection_matrix();
        assert!(pm.is_finite());
    }

    #[test]
    fn test_player_camera_third_person_and_zoom() {
        let mut cam = PlayerCamera::new(16.0 / 9.0);
        let player_pos = Vec3::ZERO;

        // 一人称から三人称へのトグル切り替え
        cam.toggle_view_mode();
        assert_eq!(cam.mode, CameraViewMode::ThirdPerson);
        assert_eq!(cam.distance, F_CHASE_CAMERA_DEFAULT);

        cam.update(player_pos, None);
        // 三人称のカメラ位置は後方に離れていること
        assert!(
            cam.current_eye
                .distance(Vec3::new(0.0, 0.0, F_1ST_PERSON_CAMERA_HEIGHT))
                > 100.0
        );

        // ズームインして最小距離を下回ると一人称へ切り替わること
        cam.zoom(10.0); // 150 - 150 = 0 -> 最小距離下回り
        assert_eq!(cam.mode, CameraViewMode::FirstPerson);

        // 一人称で手前に引くと三人称へ切り替わること
        cam.zoom(-1.0);
        assert_eq!(cam.mode, CameraViewMode::ThirdPerson);
    }

    #[test]
    fn test_player_camera_wall_clipping() {
        use fo3_nif::collision::{CollisionShape, NifCollisionData, RigidBodyData};
        use fo3_nif::{Fallout3HavokMaterial, Fallout3Layer};
        use fo3_physics::RapierPhysicsWorld;

        let mut cam = PlayerCamera::new(16.0 / 9.0);
        let player_pos = Vec3::ZERO;
        cam.mode = CameraViewMode::ThirdPerson;
        cam.distance = 200.0;

        let mut physics = RapierPhysicsWorld::new();
        // プレイヤー後方 Y=80.0 の位置に壁コライダー (Box: 100 x 10 x 100) を配置
        let wall_body = RigidBodyData {
            shape: CollisionShape::Box {
                half_extents: [50.0, 5.0, 50.0],
                center: [0.0, 0.0, 0.0],
                material: Fallout3HavokMaterial::Stone,
            },
            mass: 0.0,
            friction: 0.5,
            restitution: 0.0,
            linear_damping: 0.0,
            angular_damping: 0.0,
            layer: Fallout3Layer::Static,
            translation: [0.0, 0.0, 0.0],
            rotation: [0.0, 0.0, 0.0, 1.0],
        };
        let col_data = NifCollisionData {
            bodies: vec![wall_body],
        };
        physics.add_nif_collision(
            &col_data,
            Vec3::new(0.0, 80.0, F_1ST_PERSON_CAMERA_HEIGHT),
            glam::Quat::IDENTITY,
        );

        cam.update(player_pos, Some(&physics));

        // 理想距離は 200.0 だが、Y=80.0 に壁があるため、カメラは壁手前に制限されていること
        let focal = cam.focal_point(player_pos);
        let actual_dist = cam.current_eye.distance(focal);
        assert!(
            actual_dist < 100.0,
            "壁に遮蔽されてカメラ距離が短縮されていること: actual_dist={}",
            actual_dist
        );
    }

// ---- Step 17: 原典カメラノード駆動 (FUN_0077d670 一人称分岐) ----

#[test]
fn node_driven_eye_uses_camera1st_position() {
    let mut cam = PlayerCamera::new(16.0 / 9.0);
    let node = CameraNodePose {
        world_position: Vec3::new(10.0, 20.0, 30.0),
        world_rotation: Mat3::IDENTITY,
    };
    let (yaw0, pitch0) = (cam.yaw, cam.pitch);
    cam.update_from_camera_nodes(&node, None, 0.0, false);
    // 目位置はノード位置そのもの。向きは保持角のまま (通常分岐)。
    assert_eq!(cam.current_eye, Vec3::new(10.0, 20.0, 30.0));
    assert_eq!((cam.yaw, cam.pitch), (yaw0, pitch0));
}

#[test]
fn node_driven_eye_ignores_sneak_height_lerp() {
    // S17-8: 標準の一人称目位置はノード駆動であり、focal_point 側の
    // しゃがみ固定高補間 (発明値 76.0) は混入しない。しゃがみ時の
    // 目線低下はスニーク姿勢の KF がノード自体を下げることで生じる。
    let mut cam = PlayerCamera::new(16.0 / 9.0);
    cam.crouch_factor = 1.0;
    let node = CameraNodePose {
        world_position: Vec3::new(1.0, 2.0, 96.0),
        world_rotation: Mat3::IDENTITY,
    };
    cam.update_from_camera_nodes(&node, None, 0.0, false);
    assert_eq!(cam.current_eye, Vec3::new(1.0, 2.0, 96.0));
}

#[test]
fn node_driven_eye_blends_toward_camera3rd() {
    let mut cam = PlayerCamera::new(16.0 / 9.0);
    let first = CameraNodePose {
        world_position: Vec3::new(0.0, 0.0, 100.0),
        world_rotation: Mat3::IDENTITY,
    };
    let third = CameraNodePose {
        world_position: Vec3::new(0.0, -50.0, 150.0),
        world_rotation: Mat3::IDENTITY,
    };
    cam.update_from_camera_nodes(&first, Some(&third), 0.5, false);
    assert_eq!(cam.current_eye, Vec3::new(0.0, -25.0, 125.0));
    // ブレンド率 0 では Camera3rd へ寄らない
    cam.update_from_camera_nodes(&first, Some(&third), 0.0, false);
    assert_eq!(cam.current_eye, Vec3::new(0.0, 0.0, 100.0));
}

#[test]
fn node_driven_rotation_sets_yaw_and_pitch() {
    let mut cam = PlayerCamera::new(16.0 / 9.0);
    // ノードが X 軸まわりに 0.52 rad 傾いた姿勢 (モデル正面 +Y が上を向く)
    let rot = Mat3::from_axis_angle(Vec3::X, 0.52);
    let node = CameraNodePose {
        world_position: Vec3::ZERO,
        world_rotation: rot,
    };
    let (yaw0, pitch0) = (cam.yaw, cam.pitch);
    cam.update_from_camera_nodes(&node, None, 0.0, true);
    // 実効の向きはノード由来になるが、保持角は原典どおり不変
    // (FUN_0077d670 のノード回転分岐は DAT_0107ba1c / DAT_0107ba14 へ
    // 書き戻さない)。
    assert!((cam.effective_pitch() - 0.52).abs() < 1e-5, "pitch={}", cam.effective_pitch());
    assert_eq!((cam.yaw, cam.pitch), (yaw0, pitch0));
    // 視線方向がノードの写す +Y と一致すること
    let expect = rot * Vec3::Y;
    let fwd = cam.forward_vector();
    assert!(
        (fwd - expect).length() < 1e-5,
        "fwd {:?} != node forward {:?}",
        fwd,
        expect
    );
}

#[test]
fn node_orientation_does_not_leak_into_held_angles_after_release() {
    // Step 17 スライス4 回帰: 拘束区間 (出生シーン) でノードが上向きの
    // 姿勢を出し続けても、Looking が有効化された区間 (CG01) へ移ると
    // 視点は保持角へ戻らなければならない。旧実装はノード由来の pitch を
    // 保持角へ書いていたため、移行後もカメラが上を向いたままになった。
    let mut cam = PlayerCamera::new(16.0 / 9.0);
    assert_eq!(cam.pitch, 0.0);
    // 上向き 0.9 rad のノード姿勢 (ベビーベッドで見上げる原典の視点相当)
    let node = CameraNodePose {
        world_position: Vec3::new(0.0, 0.0, 60.0),
        world_rotation: Mat3::from_axis_angle(Vec3::X, 0.9),
    };
    // 拘束区間のフレーム列: 毎フレーム通常経路 (update) の後に拘束側が
    // ノード視点を適用する本番の順序を再現する。
    for _ in 0..30 {
        cam.update(Vec3::ZERO, None);
        cam.update_from_camera_nodes(&node, None, 0.0, true);
        // 拘束中は実効ピッチがノード由来 (見上げ) であること
        assert!((cam.effective_pitch() - 0.9).abs() < 1e-5);
        assert_eq!(cam.pitch, 0.0, "保持ピッチがノードに汚染されている");
    }
    // Looking 有効化後の通常フレーム: 視点は保持角 (水平) へ戻る
    cam.update(Vec3::ZERO, None);
    assert!((cam.effective_pitch() - 0.0).abs() < 1e-5);
    let fwd = cam.forward_vector();
    assert!(fwd.z.abs() < 1e-5, "視線が水平へ戻っていない: {:?}", fwd);
}

#[test]
fn camera_height_field_drives_first_person_focal() {
    let mut cam = PlayerCamera::new(16.0 / 9.0);
    // 既定値は成人スケルトン実測値
    assert_eq!(cam.camera_height, F_1ST_PERSON_CAMERA_HEIGHT);
    // モデルが変われば (例: 幼児モデル) 高さはロード時に差し替わる
    cam.camera_height = 60.0;
    let feet = Vec3::new(1.0, 2.0, 3.0);
    assert_eq!(cam.focal_point(feet), Vec3::new(1.0, 2.0, 63.0));
}
