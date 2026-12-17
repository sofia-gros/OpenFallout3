use super::*;
use fo3_vfs::VfsManager;


    #[test]
    fn test_locomotion_state_transitions() {
        let mut vfs = VfsManager::new();
        let mut sm = LocomotionStateMachine::new(&mut vfs);

        // 初期ステートは Idle
        assert_eq!(sm.current_state, LocomotionState::Idle);

        // 前進歩行 (Wキー、Shiftなし、しゃがみなし)
        sm.update_state(true, false, false, false, false, false, false, true, false, false);
        assert_eq!(sm.current_state, LocomotionState::WalkForward);

        // 前進走行 (Wキー + Shift、しゃがみなし)
        sm.update_state(true, false, false, false, true, false, false, true, false, false);
        assert_eq!(sm.current_state, LocomotionState::RunForward);

        // しゃがみ待機 (Ctrlキー、移動なし)
        sm.update_state(false, false, false, false, false, false, true, true, false, false);
        assert_eq!(sm.current_state, LocomotionState::SneakIdle);

        // しゃがみ前進歩行 (Wキー + Ctrl)
        sm.update_state(true, false, false, false, false, false, true, true, false, false);
        assert_eq!(sm.current_state, LocomotionState::SneakWalkForward);

        // ジャンプ (Space)
        sm.update_state(true, false, false, false, true, true, false, true, false, false);
        assert_eq!(sm.current_state, LocomotionState::JumpStart);

        // 空中滞空
        sm.state_elapsed = 0.5;
        sm.update_state(true, false, false, false, true, false, false, false, false, false);
        assert_eq!(sm.current_state, LocomotionState::JumpLoop);

        // 着地してキー入力なし -> Idle
        sm.update_state(false, false, false, false, false, false, false, true, false, false);
        assert_eq!(sm.current_state, LocomotionState::Idle);
    }

    /// 静止旋回ステートの選択 (S-PLR-10)。
    #[test]
    fn test_locomotion_turn_selection() {
        let mut vfs = VfsManager::new();
        let mut sm = LocomotionStateMachine::new(&mut vfs);

        // 静止 + 左旋回入力 -> TurnLeft
        sm.update_state(false, false, false, false, false, false, false, true, true, false);
        assert_eq!(sm.current_state, LocomotionState::TurnLeft);

        // 静止 + 右旋回入力 -> TurnRight
        sm.update_state(false, false, false, false, false, false, false, true, false, true);
        assert_eq!(sm.current_state, LocomotionState::TurnRight);

        // 旋回入力が消えれば Idle へ戻る
        sm.update_state(false, false, false, false, false, false, false, true, false, false);
        assert_eq!(sm.current_state, LocomotionState::Idle);

        // 移動入力があれば旋回より移動が優先される
        sm.update_state(true, false, false, false, false, false, false, true, true, false);
        assert_eq!(sm.current_state, LocomotionState::WalkForward);

        // スニーク中は旋回ステートを選ばない (スニーク待機のまま)
        sm.update_state(false, false, false, false, false, false, true, true, true, false);
        assert_eq!(sm.current_state, LocomotionState::SneakIdle);
    }

    /// 年齢・クラス別の経路振り分け (S-PLR-3 / S-PLR-2)。
    #[test]
    fn test_locomotion_path_routing() {
        let mut vfs = VfsManager::new();

        // 三人称・成人: 方向系は locomotion\male\、ジャンプは _male ルート
        let mut body = LocomotionStateMachine::new(&mut vfs);
        assert_eq!(
            body.resolve_path(LocomotionState::WalkForward),
            "meshes\\characters\\_male\\locomotion\\male\\mtforward.kf"
        );
        assert_eq!(
            body.resolve_path(LocomotionState::JumpLoop),
            "meshes\\characters\\_male\\mtjumploop.kf"
        );

        // 三人称・子供: 方向系は child 表、非方向系は成人表
        body.set_young(true);
        assert_eq!(
            body.resolve_path(LocomotionState::RunLeft),
            "meshes\\characters\\_male\\locomotion\\child\\mtfastleft.kf"
        );
        assert_eq!(
            body.resolve_path(LocomotionState::Idle),
            "meshes\\characters\\_male\\locomotion\\mtidle.kf"
        );

        // 三人称・幼児: 体は子供表 (一人称ツリーを体へ流さない)
        body.set_young(false);
        body.set_toddler(true);
        let p = body.resolve_path(LocomotionState::WalkRight);
        assert_eq!(p, "meshes\\characters\\_male\\locomotion\\child\\mtright.kf");

        // 一人称腕・成人: クラス接頭辞で系統が切り替わる
        let mut arms = LocomotionStateMachine::new_first_person(&mut vfs);
        assert_eq!(
            arms.resolve_path(LocomotionState::WalkForward),
            "meshes\\characters\\_1stperson\\locomotion\\mtforward.kf"
        );
        arms.set_weapon_class(1);
        assert_eq!(
            arms.resolve_path(LocomotionState::WalkForward),
            "meshes\\characters\\_1stperson\\locomotion\\1hmforward.kf"
        );
        arms.set_weapon_class(3);
        assert_eq!(
            arms.resolve_path(LocomotionState::JumpLand),
            "meshes\\characters\\_1stperson\\1hpjumpland.kf"
        );
        // 方向セットの無いクラス (2HR=5) は mt 系統へフォールバック
        arms.set_weapon_class(5);
        assert_eq!(
            arms.resolve_path(LocomotionState::RunRight),
            "meshes\\characters\\_1stperson\\locomotion\\mtfastright.kf"
        );

        // 一人称腕・幼児: 方向系は幼児表、待機は成人一人称表
        arms.set_weapon_class(0);
        arms.set_toddler(true);
        assert_eq!(
            arms.resolve_path(LocomotionState::WalkBackward),
            "meshes\\characters\\_1stperson\\locomotion\\toddler\\mtbackward_toddler.kf"
        );
        assert_eq!(
            arms.resolve_path(LocomotionState::Idle),
            "meshes\\characters\\_1stperson\\mtidle.kf"
        );
    }
