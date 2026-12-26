//! トリガー体積 (XPRM プリミティブ) の侵入判定とスクリプト発火。
//!
//! 原典では、XPRM を持つ配置は Havok のファントム形状として
//! 物理ワールドへ登録され、アクターのキャラクタ形状が体積へ
//! 出入りすると配置スクリプトの OnTriggerEnter (種別 26) /
//! OnTrigger (24) / OnTriggerLeave (27) ブロックが発火する
//! (ブロック種別は fo3_script の scda::block_type)。
//!
//! 移植側にはこの侵入検出が存在せず、トリガー依存の進行
//! (例: CG01 ステージ 12 = DadTrigger へのプレイヤー侵入) が
//! 実シェルで永遠に発火しなかった (ヘッドレス駆動はリグ側の
//! 手動発火で代替していた)。本モジュールが台帳の構築
//! (セルスクリプト登録時) と毎フレームの侵入判定・発火を担う。
//!
//! 体積の正典: REFR の XPRM (fo3_esm の TriggerPrimitive)。
//! 中心は配置原点、半寸法/半径は bounds × XSCL、姿勢は配置回転
//! (ローダと同じ NiTransform::from_euler_xyz 合成)。種別 2 は球
//! (半径 = bounds[0])、種別 1 と 3 は箱として扱う (種別 3 は
//! 出荷データ全サンプルが薄い箱状であることを実測済み。
//! PLAYER-MOVEMENT-REPORT 項目 4 のセンサス参照)。
//!
//! 判定対象の形状: プレイヤーは実カプセル (足元位置・全高・
//! 半径はキャラクタコントローラの実寸)、NPC は足元位置の点
//! (NPC 側に物理形状が無いための近似。シームとして
//! PLAYER-MOVEMENT-REPORT に記録)。

use crate::renderer_backend::RendererBackend;
use crate::GameState;
use fo3_esm::{FormId, RefrRecord};
use fo3_gamebryo_core::NiTransform;
use fo3_script::scda::block_type;
use glam::{Mat3, Vec3};
use std::collections::HashSet;

/// トリガー体積の形状 (XPRM 種別から構築)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum TriggerShape {
    /// 箱 (種別 1 / 3)。半寸法はローカル軸方向。
    Box { half_extents: Vec3 },
    /// 球 (種別 2)。
    Sphere { radius: f32 },
}

/// 台帳の 1 件: トリガー配置と、その体積・発火可能ブロック・
/// 現在内側にいるアクター集合。
pub struct TriggerVolume {
    /// トリガー配置の FormID。
    pub refr: FormId,
    /// 体積中心 (ワールド座標 = 配置位置)。
    pub center: Vec3,
    /// 配置回転 (ワールド→ローカルは転置で得る直交行列)。
    pub rotation: Mat3,
    /// 体積形状 (スケール適用済み)。
    pub shape: TriggerShape,
    /// OnTriggerEnter ブロックを持つか。
    pub has_enter: bool,
    /// OnTrigger ブロックを持つか。
    pub has_stay: bool,
    /// OnTriggerLeave ブロックを持つか。
    pub has_leave: bool,
    /// 前回評価で内側だったアクター集合 (辺検出用)。
    inside: HashSet<FormId>,
}

impl TriggerVolume {
    /// カプセル (足元位置・全高・半径) と体積の重なり判定。
    /// 半径 0 のときは足元点の包含判定になる。
    pub fn intersects(&self, feet: Vec3, height: f32, radius: f32) -> bool {
        // ワールド→ローカル (回転の転置 = 逆回転)。
        let base = self.rotation.transpose() * (feet - self.center);
        // カプセルの軸区間 (球心の軌跡): [半径, 全高 - 半径]。
        let lo = radius.min(height * 0.5);
        let hi = (height - radius).max(lo);
        let a = base + Vec3::new(0.0, 0.0, lo);
        let b = base + Vec3::new(0.0, 0.0, hi);
        match self.shape {
            TriggerShape::Sphere { radius: r } => {
                // 区間と原点の最短距離が r + カプセル半径以下。
                let ab = b - a;
                let len2 = ab.length_squared();
                let t = if len2 > 0.0 {
                    (-a.dot(ab) / len2).clamp(0.0, 1.0)
                } else {
                    0.0
                };
                let closest = a + ab * t;
                closest.length() <= r + radius
            }
            TriggerShape::Box { half_extents } => {
                // 箱をカプセル半径だけ膨らませ、区間との交差を
                // スラブ法で判定する。
                let half = half_extents + Vec3::splat(radius);
                let d = b - a;
                let mut tmin = 0.0f32;
                let mut tmax = 1.0f32;
                for axis in 0..3 {
                    let (start, dir, h) = (a[axis], d[axis], half[axis]);
                    if dir.abs() < 1e-9 {
                        if start.abs() > h {
                            return false;
                        }
                    } else {
                        let mut t1 = (-h - start) / dir;
                        let mut t2 = (h - start) / dir;
                        if t1 > t2 {
                            std::mem::swap(&mut t1, &mut t2);
                        }
                        tmin = tmin.max(t1);
                        tmax = tmax.min(t2);
                        if tmin > tmax {
                            return false;
                        }
                    }
                }
                true
            }
        }
    }
}

/// 発火予定 (対象配置, 侵入者, ブロック種別)。
type TriggerEvent = (FormId, FormId, u16);

impl GameState {
    /// セルのスクリプト登録時に、トリガーブロックを持つスクリプトが
    /// 付いた XPRM 配置を台帳へ登録する。同じ配置の再登録は冪等
    /// (セル再入場で二重登録しない)。
    pub fn register_trigger_volume(&mut self, refr: &RefrRecord, script: FormId) {
        if self.ai.trigger_volumes.iter().any(|t| t.refr == refr.form_id) {
            return;
        }
        let Some(prim) = refr.primitive else {
            return;
        };
        let Some(record) = self.master_context.script_map.get(&script) else {
            return;
        };
        if record.bytecode.is_empty() {
            return;
        }
        let Ok(program) = self.vm.scda_program(record) else {
            return;
        };
        let has = |bt: u16| program.blocks.iter().any(|b| b.block_type == bt);
        let (has_enter, has_stay, has_leave) = (
            has(block_type::ON_TRIGGER_ENTER),
            has(block_type::ON_TRIGGER),
            has(block_type::ON_TRIGGER_LEAVE),
        );
        if !(has_enter || has_stay || has_leave) {
            return;
        }
        let shape = match prim.prim_type {
            2 => TriggerShape::Sphere {
                radius: prim.bounds[0] * refr.scale,
            },
            _ => TriggerShape::Box {
                half_extents: Vec3::from_array(prim.bounds) * refr.scale,
            },
        };
        let transform = NiTransform::from_euler_xyz(
            Vec3::from_array(refr.position),
            Vec3::from_array(refr.rotation),
            refr.scale,
        );
        self.ai.trigger_volumes.push(TriggerVolume {
            refr: refr.form_id,
            center: transform.translation,
            rotation: transform.rotation,
            shape,
            has_enter,
            has_stay,
            has_leave,
            inside: HashSet::new(),
        });
    }

    /// 毎フレームの侵入判定とブロック発火。プレイヤーとシーン内
    /// アクターを全台帳体積と突き合わせ、入場辺で OnTriggerEnter、
    /// 滞在中は毎フレーム OnTrigger、退出辺で OnTriggerLeave を
    /// 本番ディスパッチャ経由で実行する。無効化中・停止中の
    /// 配置は原典どおり発火しない。
    pub fn update_triggers(&mut self, scene: &dyn RendererBackend) {
        if self.ai.trigger_volumes.is_empty() {
            return;
        }
        // 判定対象: (アクター, 足元位置, 全高, 半径)。
        let mut actors: Vec<(FormId, Vec3, f32, f32)> = Vec::new();
        let cc = &self.player.character_controller;
        let base_height = 2.0 * cc.feet_offset();
        let base_radius = cc.radius;
        actors.push((FormId(0x14), cc.feet_position(), base_height, base_radius));
        for actor in scene.actors() {
            let s = actor.world_transform.scale.max(0.1);
            actors.push((
                FormId(actor.form_id),
                actor.world_transform.translation,
                base_height * s,
                base_radius * s,
            ));
        }

        let mut events: Vec<TriggerEvent> = Vec::new();
        let mut volumes = std::mem::take(&mut self.ai.trigger_volumes);
        for volume in &mut volumes {
            if self.vm.disabled_objects.contains(&volume.refr)
                || self.dispatcher.is_suspended(volume.refr)
            {
                volume.inside.clear();
                continue;
            }
            for (actor, feet, height, radius) in &actors {
                let now_inside = volume.intersects(*feet, *height, *radius);
                let was_inside = volume.inside.contains(actor);
                if now_inside && !was_inside {
                    volume.inside.insert(*actor);
                    if volume.has_enter {
                        events.push((volume.refr, *actor, block_type::ON_TRIGGER_ENTER));
                    }
                    if volume.has_stay {
                        events.push((volume.refr, *actor, block_type::ON_TRIGGER));
                    }
                } else if now_inside && was_inside {
                    if volume.has_stay {
                        events.push((volume.refr, *actor, block_type::ON_TRIGGER));
                    }
                } else if !now_inside && was_inside {
                    volume.inside.remove(actor);
                    if volume.has_leave {
                        events.push((volume.refr, *actor, block_type::ON_TRIGGER_LEAVE));
                    }
                }
            }
        }
        self.ai.trigger_volumes = volumes;

        for (target, actor, bt) in events {
            if let Err(e) = self.dispatcher.dispatch_trigger(target, actor, bt, &mut self.vm) {
                eprintln!("[Trigger] ブロック実行エラー (対象 {target:?}): {e:?}");
            }
        }
    }
}
