//! 視線・対面 (S-NPC-1) と瞬きドライバ (S-NPC-2)。
//!
//! S-NPC-1: 原典では会話相手へ体と頭が向き、頭部は話者を追従する。
//! ポートではスクリプト `Look` が VM ローカルへ数値を書くだけで
//! 読み手が存在せず、会話開始時に対面する処理も無かった。本モジュール
//! が `AiManager::look_targets` (供給源: スクリプト Look の消費と
//! Dialogue パッケージの会話相手) を体と頭の向きへ変換する:
//! - 体: 経路追従中でなく家具着席中でもないアクターは、目標へ
//!   体の yaw を向ける (経路追従と同じ回転規約)。
//! - 頭: アクター更新 (ポーズ評価) の後に `Bip01 Head` のボーン
//!   上書きとして残差 (体の向きとの差分) を適用する。適用は
//!   ワールド回転の誤差 (yaw / pitch) を親ボーン (Bip01 Neck1) の
//!   ワールド回転でローカルへ戻して行う。
//!
//! 頭上書きの限界 (台帳 S-NPC-1 残件): ポーズ合成はクリップの
//! チャンネルが優先される (apply_clip_pose はクリップが動かす
//! ボーンの上書きを差し替える) ため、頭ボーンをアニメーションする
//! クリップの再生中は頭追従が効かない。原典はアニメーション更新の
//! 後に頭部追従を合成するが、ポートの描画層にはポーズ後の合成点が
//! 無く、合成点の新設は描画層レーンの担当として残す。体の対面と、
//! 頭チャンネルを持たないクリップ (家具着席アイドル等) での頭追従
//! は本モジュールで成立する。
//!
//! S-NPC-2: TRI の BlinkLeft / BlinkRight チャンネル (モディファイア
//! 0 / 1) は評価器まで存在したが、本番で重みを書くコードが無く全
//! NPC が瞬きしなかった。本モジュールがアクター別の決定的タイマー
//! で瞬き包絡を生成し、顔重みの合成点 (リップシンク割り当ての直後)
//! で max 合成する。瞬き間隔・持続の原典値は未同定のため、間隔は
//! アクターごとに決定化した 2.2〜5.0 秒、包絡は 0.16 秒の sin 半周期
//! とし、原典値の同定を台帳に残す (値は見た目の安全域として置く)。

use fo3_esm::FormId;
use glam::{Mat3, Quat, Vec3};
use std::collections::HashMap;

use crate::ai::AiManager;
use crate::GameState;

/// 頭部追従の yaw 安全クランプ (ラジアン)。体の対面が主で頭は
/// 残差のみを担うため、大きな角度は体側の問題として残す。
const HEAD_YAW_LIMIT: f32 = 1.15;
/// 頭部追従の pitch 安全クランプ (ラジアン)。
const HEAD_PITCH_LIMIT: f32 = 0.55;
/// 瞬き包絡の持続秒数。
const BLINK_DURATION: f32 = 0.16;

/// 瞬きドライバのアクター別状態 (`AiManager::blink_states`)。
#[derive(Clone, Copy, Debug)]
pub struct BlinkState {
    /// 次の瞬きまでの残り秒数。
    pub countdown: f32,
    /// 瞬き中の経過秒数 (負数 = 瞬きしていない)。
    pub phase: f32,
    /// 瞬き回数 (間隔決定化の種)。
    pub cycle: u32,
}

impl BlinkState {
    fn new(form_id: FormId) -> Self {
        Self {
            countdown: blink_interval(form_id, 0),
            phase: -1.0,
            cycle: 0,
        }
    }
}

/// アクターと回数から決定的に瞬き間隔 (2.2〜5.0 秒) を決める。
/// 乱数源を持たない再現可能な値にし、ヘッドレステストで検証可能に
/// する (原典の間隔分布は未同定 — 台帳 S-NPC-2)。
fn blink_interval(form_id: FormId, cycle: u32) -> f32 {
    let h = form_id
        .0
        .wrapping_mul(2_654_435_761)
        .wrapping_add(cycle.wrapping_mul(97) ^ 0x9E37_79B9);
    2.2 + ((h >> 8) % 280) as f32 / 100.0
}

/// 瞬きタイマーを進め、現在の瞬き重み (0.0〜1.0) を返す。
/// 顔重みの合成点から毎フレーム呼ぶ。
pub fn blink_weight(ai: &mut AiManager, form_id: FormId, dt: f32) -> f32 {
    let state = ai
        .blink_states
        .entry(form_id)
        .or_insert_with(|| BlinkState::new(form_id));
    if state.phase >= 0.0 {
        state.phase += dt;
        if state.phase >= BLINK_DURATION {
            state.phase = -1.0;
            state.cycle = state.cycle.wrapping_add(1);
            state.countdown = blink_interval(form_id, state.cycle);
            0.0
        } else {
            (state.phase / BLINK_DURATION * std::f32::consts::PI).sin()
        }
    } else {
        state.countdown -= dt;
        if state.countdown <= 0.0 {
            state.phase = 0.0;
            (0.0f32).max(0.0)
        } else {
            0.0
        }
    }
}

/// 視線目標のワールド位置を解決する: シーンアクター → 配置詳細 →
/// プレイヤー足元の順 (プレイヤーはシーンに居ない駆動系でも
/// コントローラ位置が正本)。
pub fn look_target_position(
    game: &GameState,
    scene_positions: &HashMap<u32, Vec3>,
    target: FormId,
) -> Option<Vec3> {
    if target == FormId(0x00000014) {
        // プレイヤーの足元ではなく目線位置を注視させる (足元を見ると全員が下を向く)。
        return Some(game.player.player_camera.current_eye);
    }
    const NPC_EYE_HEIGHT: f32 = 108.0;
    if let Some(p) = scene_positions.get(&target.0) {
        return Some(*p + Vec3::new(0.0, 0.0, NPC_EYE_HEIGHT));
    }
    if let Some(d) = game.ai.refr_details.get(&target) {
        return Some(d.position + Vec3::new(0.0, 0.0, NPC_EYE_HEIGHT));
    }
    if let Some(p) = game.ai.refr_positions.get(&target) {
        return Some(*p + Vec3::new(0.0, 0.0, NPC_EYE_HEIGHT));
    }
    None
}

/// 体の yaw を目標へ向ける (経路追従と同じ回転規約: 進行方向 d に
/// 対し yaw = atan2(d.y, d.x) - π/2)。
pub fn apply_body_facing(
    actor: &mut fo3_render::RenderActorInstance,
    target_pos: Vec3,
) {
    let pos = actor.world_transform.translation;
    let dir = Vec3::new(target_pos.x - pos.x, target_pos.y - pos.y, 0.0);
    if dir.length_squared() < 1.0 {
        return;
    }
    let dir = dir.normalize();
    let yaw = dir.y.atan2(dir.x) - std::f32::consts::FRAC_PI_2;
    actor.world_transform.rotation = Mat3::from_rotation_z(yaw);
}

/// 頭部追従: 現在ポーズの頭ワールド回転から目標方向への誤差を
/// 計算し、`Bip01 Head` のローカル回転上書きとして仕掛ける。
/// 上書きは次フレームのポーズ評価で (クリップが頭を動かさない
/// 限り) 効く。目標が無い場合は呼び出し側が上書きを除去する。
pub fn apply_head_tracking(
    actor: &mut fo3_render::RenderActorInstance,
    target_pos: Vec3,
) {
    // 重要 (症状#2 蓄積フィードバック防止):
    // 前フレームの post_head_override が anim_pose.overrides["Bip01 Head"] に
    // 残ったまま head.world_rotation を読むと、毎フレーム delta が乗算蓄積されて
    // 頭が高速回転し続ける。必ず上書きを外した素のポーズ基準で評価する。
    actor.anim_pose.overrides.remove("Bip01 Head");
    let root = actor.world_transform;
    let Some(head) = crate::player::camera_node_pose(
        &actor.skeleton_nif,
        &actor.anim_pose,
        &root,
        "Bip01 Head",
    ) else {
        actor.post_head_override = None;
        return;
    };
    let Some(neck) = crate::player::camera_node_pose(
        &actor.skeleton_nif,
        &actor.anim_pose,
        &root,
        "Bip01 Neck1",
    ) else {
        actor.post_head_override = None;
        return;
    };
    let to_target = target_pos - head.world_position;
    if to_target.length_squared() < 1.0 {
        return;
    }
    let d = to_target.normalize();
    // 3ds Max Biped (`Bip01 Head`) のローカル軸はワールド Z-up と一致しないため、
    // 頭ボーンのローカル +Y を正面と仮定すると全員が右下へ傾く。
    // アクターのワールド正面ベクトル (world_transform.rotation * +Y) を基準に
    // 目標方向との yaw / pitch 差分を計算し、現在の頭ワールド回転へ合成する。
    let f = (actor.world_transform.rotation * Vec3::Y).normalize();

    // yaw 誤差 (Z 軸まわり、XY 投影の符号付き角度)。
    let yaw_err = {
        let fx = Vec3::new(f.x, f.y, 0.0);
        let dx = Vec3::new(d.x, d.y, 0.0);
        if fx.length_squared() < 1e-6 || dx.length_squared() < 1e-6 {
            0.0
        } else {
            let fx = fx.normalize();
            let dx = dx.normalize();
            let cross_z = fx.x * dx.y - fx.y * dx.x;
            cross_z.atan2(fx.dot(dx))
        }
    };
    // pitch 誤差 (仰角の差)。
    let pitch_err = {
        let pf = f.z.atan2((f.x * f.x + f.y * f.y).sqrt());
        let pd = d.z.atan2((d.x * d.x + d.y * d.y).sqrt());
        pd - pf
    };
    let yaw = yaw_err.clamp(-HEAD_YAW_LIMIT, HEAD_YAW_LIMIT);
    let pitch = pitch_err.clamp(-HEAD_PITCH_LIMIT, HEAD_PITCH_LIMIT);
    if yaw.abs() < 1e-4 && pitch.abs() < 1e-4 {
        return;
    }
    // ワールド空間での補正回転: yaw は Z 軸、pitch は現在の右軸。
    let right = {
        let r = f.cross(Vec3::Z);
        if r.length_squared() < 1e-6 {
            Vec3::X
        } else {
            r.normalize()
        }
    };
    let delta = Quat::from_axis_angle(right, pitch) * Quat::from_rotation_z(yaw);
    let desired_world = Mat3::from_quat(delta) * head.world_rotation;
    let local = neck.world_rotation.inverse() * desired_world;
    let q = Quat::from_mat3(&local);
    actor.post_head_override = Some(q);
    actor.anim_pose.overrides.insert(
        "Bip01 Head".to_string(),
        fo3_render::animation::BoneTransformOverride {
            translation: None,
            rotation: Some(q),
            scale: None,
        },
    );
}

/// 頭部追従の上書きを取り除く (目標が消えたフレームで呼ぶ)。
pub fn clear_head_tracking(actor: &mut fo3_render::RenderActorInstance) {
    actor.post_head_override = None;
    actor.anim_pose.overrides.remove("Bip01 Head");
}
