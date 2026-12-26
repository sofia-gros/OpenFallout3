//! ロコモーション状態機械。三人称体用と一人称腕用の
//! 2 バリアントを持ち、年齢 (成人/子供/幼児) と武器クラスに
//! 応じて `state.rs` の経路表からクリップ集合を選ぶ。
//!
//! 経路の振り分け (S-PLR-3):
//! - 三人称体: 子供・幼児の区間は方向 8 件を子供表から、
//!   それ以外を成人表から取る。幼児表 (一人称ツリー) を
//!   三人称体へ流すことはしない。
//! - 一人称腕: 幼児の区間は方向 8 件を幼児表から、
//!   それ以外を武器クラス別の一人称表から取る。

use std::collections::HashMap;
use std::sync::Arc;

use fo3_nif::NifFile;
use fo3_render::animation::{AnimationClip, AnimationPlayer, SkeletonPose};
use fo3_vfs::VfsManager;

use super::state::LocomotionState;

/// 状態機械の担当アクター種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum LocomotionVariant {
    /// 三人称体アクター。
    ThirdPerson,
    /// 一人称腕アクター。
    FirstPerson,
}

/// 読み込み済み構成の識別キー (再読込の要否判定用)。
type ConfigKey = (LocomotionVariant, bool, bool, u32);

/// ロコモーションアニメーションの状態機械。
pub struct LocomotionStateMachine {
    /// 現在のロコモーション状態。
    pub current_state: LocomotionState,
    /// 現在の状態に入ってからの経過時間 (秒)。
    pub state_elapsed: f32,
    /// 状態ごとのアニメーションプレイヤーと KF データ。
    pub players: HashMap<LocomotionState, (AnimationPlayer, Arc<NifFile>)>,
    /// 直前の状態 (遷移検出用)。
    pub prev_state: LocomotionState,
    /// 幼児フラグ (SetPCToddler 由来)。三人称体では方向系を
    /// 子供表へ、一人称腕では方向系を幼児表へ振り分ける。
    pub toddler: bool,
    /// 子供フラグ (SetPCYoung 由来)。三人称体の方向系を
    /// 子供表へ振り分ける (一人称腕には子供セットが無い)。
    pub young: bool,
    /// 担当アクター種別。
    pub variant: LocomotionVariant,
    /// 装備武器の DNAM アニメーション種別 (一人称表の
    /// クラス接頭辞選択用。三人称表では未使用)。
    pub weapon_class: u32,
    /// 現在読み込まれているクリップ集合の構成キー。
    loaded_key: Option<ConfigKey>,
}

impl LocomotionStateMachine {
    /// 三人称体用の状態機械を生成し、成人表のクリップを
    /// 読み込む。
    pub fn new(vfs: &mut VfsManager) -> Self {
        Self::with_variant(vfs, LocomotionVariant::ThirdPerson)
    }

    /// 一人称腕用の状態機械を生成し、素手クラスの一人称表
    /// のクリップを読み込む (S-PLR-2)。
    pub fn new_first_person(vfs: &mut VfsManager) -> Self {
        Self::with_variant(vfs, LocomotionVariant::FirstPerson)
    }

    fn with_variant(vfs: &mut VfsManager, variant: LocomotionVariant) -> Self {
        let mut machine = Self {
            current_state: LocomotionState::Idle,
            state_elapsed: 0.0,
            players: HashMap::new(),
            prev_state: LocomotionState::Idle,
            toddler: false,
            young: false,
            variant,
            weapon_class: 0,
            loaded_key: None,
        };
        machine.reload_clips(vfs);
        machine
    }

    fn config_key(&self) -> ConfigKey {
        (self.variant, self.toddler, self.young, self.weapon_class)
    }

    /// 現在の構成 (バリアント・年齢・武器クラス) で、状態に
    /// 対応する KF の VFS パスを解決する。
    pub fn resolve_path(&self, state: LocomotionState) -> String {
        let rel = match self.variant {
            LocomotionVariant::ThirdPerson => {
                if (self.young || self.toddler) && state.is_directional() {
                    state
                        .kf_relative_path_child()
                        .unwrap_or_else(|| state.kf_relative_path())
                } else {
                    state.kf_relative_path()
                }
                .to_string()
            }
            LocomotionVariant::FirstPerson => {
                if self.toddler {
                    state
                        .kf_relative_path_toddler()
                        .map(str::to_string)
                        .unwrap_or_else(|| state.kf_relative_path_first_person(0))
                } else {
                    state.kf_relative_path_first_person(self.weapon_class)
                }
            }
        };
        format!("meshes\\{rel}")
    }

    /// 構成が変わっていた場合にクリップ集合を読み直す。
    /// 構成が同じなら何もしない (毎フレーム呼んでよい)。
    /// 読み直し時は状態を Idle へ戻す (原典が年齢フラグ
    /// 変更時にアニメーションをリセットする規則
    /// FUN_0076e040 と、装備変更時のリセットに倣う)。
    pub fn reload_clips(&mut self, vfs: &mut VfsManager) {
        let key = self.config_key();
        if self.loaded_key == Some(key) {
            return;
        }
        self.loaded_key = Some(key);
        self.players.clear();
        for state in LocomotionState::ALL {
            let path = self.resolve_path(state);
            if let Ok(bytes) = vfs.read(&path) {
                if let Ok(kf_nif) = NifFile::read(&mut std::io::Cursor::new(bytes)) {
                    if let Some(mut clip) = AnimationClip::from_kf(&kf_nif) {
                        if state.is_directional() {
                            clip.channels.remove("Bip01");
                            clip.channels.remove("Bip01 NonAccum");
                        }
                        let player = AnimationPlayer::new(clip);
                        self.players.insert(state, (player, Arc::new(kf_nif)));
                    }
                }
            }
        }
        self.current_state = LocomotionState::Idle;
        self.prev_state = LocomotionState::Idle;
        self.state_elapsed = 0.0;
        for (player, _) in self.players.values_mut() {
            player.seek(0.0);
        }
    }

    /// 幼児フラグを設定する。値が変わった場合は状態を
    /// リセットする。クリップの読み直し自体は
    /// `reload_clips` が構成キーを見て行う。
    pub fn set_toddler(&mut self, toddler: bool) {
        if self.toddler == toddler {
            return;
        }
        self.toddler = toddler;
        self.current_state = LocomotionState::Idle;
        self.prev_state = LocomotionState::Idle;
        self.state_elapsed = 0.0;
        for (player, _) in self.players.values_mut() {
            player.seek(0.0);
        }
    }

    /// 子供フラグを設定する (`set_toddler` と同じ規則)。
    pub fn set_young(&mut self, young: bool) {
        if self.young == young {
            return;
        }
        self.young = young;
        self.current_state = LocomotionState::Idle;
        self.prev_state = LocomotionState::Idle;
        self.state_elapsed = 0.0;
        for (player, _) in self.players.values_mut() {
            player.seek(0.0);
        }
    }

    /// 装備武器の DNAM アニメーション種別を設定する。
    /// クリップの読み直しは `reload_clips` が行う。
    pub fn set_weapon_class(&mut self, weapon_class: u32) {
        self.weapon_class = weapon_class;
    }

    /// 入力からロコモーション状態を更新する。
    ///
    /// `turn_left` / `turn_right` は静止旋回 (S-PLR-10):
    /// 移動入力が無く接地している間だけ呼び出し側が立て、
    /// 旋回クリップを選択する。
    #[allow(clippy::too_many_arguments)]
    pub fn update_state(
        &mut self,
        forward: bool,
        backward: bool,
        left: bool,
        right: bool,
        running: bool,
        jumping: bool,
        sneaking: bool,
        grounded: bool,
        turn_left: bool,
        turn_right: bool,
    ) {
        let next = if jumping {
            // ジャンプ開始 → ループ。開始入力は接地中のフレームで
            // JumpStart へ入り、滞空が続く間も 0.2 秒までは
            // JumpStart を保ち、それを過ぎたら JumpLoop へ移る。
            // (旧条件は jumping && !grounded のため、開始フレーム
            // では JumpStart が選択されず到達不能だった —
            // 旋回ステートと同じ「存在するが選ばれない」欠陥。)
            let start_done =
                self.current_state == LocomotionState::JumpStart && self.state_elapsed >= 0.2;
            if start_done || (!grounded && self.current_state != LocomotionState::JumpStart) {
                LocomotionState::JumpLoop
            } else {
                LocomotionState::JumpStart
            }
        } else if !grounded && self.prev_state != LocomotionState::Idle {
            LocomotionState::JumpLoop
        } else if sneaking {
            if forward {
                if running {
                    LocomotionState::SneakRunForward
                } else {
                    LocomotionState::SneakWalkForward
                }
            } else if backward {
                LocomotionState::SneakBackward
            } else if left {
                LocomotionState::SneakLeft
            } else if right {
                LocomotionState::SneakRight
            } else {
                LocomotionState::SneakIdle
            }
        } else if forward {
            if running {
                LocomotionState::RunForward
            } else {
                LocomotionState::WalkForward
            }
        } else if backward {
            if running {
                LocomotionState::RunBackward
            } else {
                LocomotionState::WalkBackward
            }
        } else if left {
            if running {
                LocomotionState::RunLeft
            } else {
                LocomotionState::WalkLeft
            }
        } else if right {
            if running {
                LocomotionState::RunRight
            } else {
                LocomotionState::WalkRight
            }
        } else if turn_left {
            LocomotionState::TurnLeft
        } else if turn_right {
            LocomotionState::TurnRight
        } else {
            LocomotionState::Idle
        };

        // 着地遷移: 空中状態から接地した場合は JumpLand を経由する
        if (self.current_state == LocomotionState::JumpLoop
            || self.current_state == LocomotionState::JumpStart)
            && grounded
            && !jumping
            && next != LocomotionState::JumpLoop
            && next != LocomotionState::JumpStart
        {
            self.prev_state = self.current_state;
            self.current_state = LocomotionState::JumpLand;
            self.state_elapsed = 0.0;
            if let Some((player, _)) = self.players.get_mut(&LocomotionState::JumpLand) {
                player.seek(0.0);
            }
        }

        self.transition_to(next);
    }

    /// 状態遷移の共通処理 (遷移時に経過時間を戻し、
    /// 新しいクリップを先頭へシークする)。
    fn transition_to(&mut self, next: LocomotionState) {
        if next != self.current_state {
            self.prev_state = self.current_state;
            self.current_state = next;
            self.state_elapsed = 0.0;
            if let Some((player, _)) = self.players.get_mut(&next) {
                player.seek(0.0);
            }
        }
    }

    /// 外部 (三人称体の状態機械) が決めた状態へ追随する。
    /// 一人称腕の状態機械が体の状態と同じクリップ位相で
    /// 動くための入口 (S-PLR-2)。
    pub fn follow_state(&mut self, state: LocomotionState) {
        self.transition_to(state);
    }

    /// 現在の状態のアニメーションをサンプリングし、姿勢へ
    /// 書き込む。現在の状態のクリップが無い場合は Idle へ
    /// フォールバックする。
    pub fn sample_pose(&mut self, dt: f32, pose: &mut SkeletonPose) {
        self.state_elapsed += dt;

        let state = self.current_state;
        if let Some((player, kf)) = self.players.get_mut(&state) {
            let kf = Arc::clone(kf);
            player.update(&kf, dt, pose);
        } else if let Some((player, kf)) = self.players.get_mut(&LocomotionState::Idle) {
            // フォールバック: Idle アニメーション
            let kf = Arc::clone(kf);
            player.update(&kf, dt, pose);
        }
    }
}
