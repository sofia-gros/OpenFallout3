//! アニメーション静的物 (配置 ACTI/STAT) の PlayGroup 再生チェーンの
//! 実データ回帰テスト。
//!
//! オーナー実機報告 (2026-12-15, build 9831e2a): CG00 の遺伝子
//! プロジェクター (REFR 0x0008F77D, ベース ACTI 0x000274BC
//! VProjectorShow01, モデル `Dungeons\Vault\Room\VProjectorShow01.NIF`)
//! が顔選択の場面で降りてこず、静的メッシュ／オブジェクトの
//! アニメーションが全般に動かない。実 ESM で確認済みの発行側
//! (SCPT 0x000274BE が 10 秒タイマーで `playgroup Forward 0` /
//! `playgroup Backward 0` を交互に実行) は正常で、断絶は下流の
//! 評価・適用チェーンにあった:
//!
//! 1. XYZ 回転キー (`NiTransformData.rotation_type == XYZ_ROTATION`)
//!    がサンプリングされず、歯車・軸・ファン等の回転ノードが
//!    恒常的に静止していた (クォータニオンキーしか読まれなかった)。
//! 2. `AnimationPlayer` が自クリップではなくファイル内最初の
//!    `NiControllerSequence` を評価していたため、PlayGroup で
//!    指定したシーケンスと別のシーケンスが再生され、シーケンスを
//!    持たないルーズなコントローラクリップは一切評価されなかった。
//! 3. NiTriStrips 形状が剛体従属に登録されなかった (アタッチボーン
//!    がある場合のみ登録) ため、FO3 の静的物 (形状はほぼ
//!    NiTriStrips) は姿勢が計算されても行列が二度と更新されなかった。
//!
//! 検証ビークルは実ゲーム NIF の Megaton ゲートハウス
//! (`gatehouse.nif`): プロジェクターと同じく Forward / Backward の
//! 内蔵シーケンスを持ち、形状は全て NiTriStrips、回転チャンネルは
//! クォータニオン型と XYZ 型が混在する、アニメーション静的物の
//! 代表構造である。ファイルが無い環境ではスキップする
//! (実 ESM テストと同じ方式)。GPU が必要な第 2 テストは
//! アダプタが無い環境ではスキップする。

use fo3_render::animation::{AnimationClip, AnimationPlayer, SkeletonPose};
use std::sync::Arc;

fn gatehouse_path() -> Option<std::path::PathBuf> {
    if let Ok(p) = std::env::var("FO3_GATEHOUSE_NIF") {
        let p = std::path::PathBuf::from(p);
        if p.exists() {
            return Some(p);
        }
    }
    let p = std::path::PathBuf::from("/home/hatch/workspace/openfallout3/gatehouse.nif");
    if p.exists() {
        Some(p)
    } else {
        None
    }
}

fn load_gatehouse() -> Option<fo3_nif::NifFile> {
    let path = gatehouse_path()?;
    let buf = std::fs::read(path).ok()?;
    fo3_nif::NifFile::read(&mut std::io::Cursor::new(&buf)).ok()
}

fn quat_of(pose: &SkeletonPose, node: &str) -> Option<glam::Quat> {
    pose.overrides.get(node).and_then(|o| o.rotation)
}

fn trans_of(pose: &SkeletonPose, node: &str) -> Option<glam::Vec3> {
    pose.overrides.get(node).and_then(|o| o.translation)
}

fn quat_near(a: glam::Quat, b: glam::Quat) -> bool {
    // q と -q は同一回転
    let d = a.dot(b).abs();
    d > 1.0 - 1e-4
}

/// 断絶 1・2 の回帰: プレイヤーが自クリップのチャンネルを評価し、
/// XYZ 回転ノード (gear01) が時間で回転し、平行移動ノード
/// (leftgate01) が時間で移動すること。
#[test]
fn embedded_sequence_pose_advances_and_matches_own_clip() {
    let Some(nif) = load_gatehouse() else {
        eprintln!("gatehouse.nif が無いためスキップ");
        return;
    };

    // Forward (PlayGroup が VProjectorShow01 等へ発行するのと同じ指定)
    let fwd = AnimationClip::from_nif_sequence(&nif, "Forward").expect("Forward clip");
    let mut player = AnimationPlayer::new(fwd.clone());
    let mut pose = SkeletonPose::default();
    for _ in 0..20 {
        player.update(&nif, 0.1, &mut pose);
    }
    let gear_t2 = quat_of(&pose, "gear01").expect("gear01 に回転上書きがある (XYZ キー評価)");
    let gate_t2 = trans_of(&pose, "leftgate01").expect("leftgate01 に平行移動上書きがある");
    for _ in 0..30 {
        player.update(&nif, 0.1, &mut pose);
    }
    let gear_t5 = quat_of(&pose, "gear01").expect("gear01 回転");
    let gate_t5 = trans_of(&pose, "leftgate01").expect("leftgate01 平行移動");

    // 時間で実際に変化する (静止していない)
    assert!(
        !quat_near(gear_t2, gear_t5),
        "gear01 の回転が時間で変化していない: {gear_t2:?} vs {gear_t5:?}"
    );
    assert!(
        (gate_t2 - gate_t5).length() > 1.0,
        "leftgate01 の位置が時間で変化していない: {gate_t2:?} vs {gate_t5:?}"
    );

    // プレイヤーの姿勢は自クリップの直接サンプリングと一致する
    // (ファイル先頭シーケンス SpecialIdle の評価ではない)
    let t = player.current_time;
    let direct_gear = fwd
        .sample_bone_transform("gear01", t, &nif)
        .and_then(|o| o.rotation)
        .expect("Forward 直接サンプル");
    assert!(
        quat_near(gear_t5, direct_gear),
        "プレイヤー姿勢が Forward クリップと一致しない"
    );
    let direct_gate = fwd
        .sample_bone_transform("leftgate01", t, &nif)
        .and_then(|o| o.translation)
        .expect("Forward 直接サンプル (gate)");
    assert!(
        (gate_t5 - direct_gate).length() < 1e-3,
        "プレイヤー姿勢 (gate) が Forward クリップと一致しない"
    );

    // Backward を起動したプレイヤーも自クリップを評価する
    let bwd = AnimationClip::from_nif_sequence(&nif, "Backward").expect("Backward clip");
    let mut bwd_player = AnimationPlayer::new(bwd.clone());
    let mut bwd_pose = SkeletonPose::default();
    for _ in 0..50 {
        bwd_player.update(&nif, 0.1, &mut bwd_pose);
    }
    let bt = bwd_player.current_time;
    let bwd_direct = bwd
        .sample_bone_transform("gear01", bt, &nif)
        .and_then(|o| o.rotation)
        .expect("Backward 直接サンプル");
    let bwd_got = quat_of(&bwd_pose, "gear01").expect("Backward 再生で gear01 回転がある");
    assert!(
        quat_near(bwd_got, bwd_direct),
        "Backward プレイヤーが自クリップを評価していない"
    );
}

fn headless_device() -> Option<(wgpu::Device, wgpu::Queue)> {
    let instance = wgpu::Instance::default();
    let adapter = pollster::block_on(instance.request_adapter(
        &wgpu::RequestAdapterOptions {
            power_preference: wgpu::PowerPreference::LowPower,
            force_fallback_adapter: true,
            compatible_surface: None,
        },
    ))?;
    let (device, queue) = pollster::block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("static-object-animation-test"),
            required_features: wgpu::Features::empty(),
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    ))
    .ok()?;
    Some((device, queue))
}

/// モデル行列バッファの先頭 Mat4 を読み戻す。
fn read_model_matrix(
    device: &wgpu::Device,
    queue: &wgpu::Queue,
    mesh: &fo3_render::scene::RenderMesh,
) -> glam::Mat4 {
    let staging = device.create_buffer(&wgpu::BufferDescriptor {
        label: Some("readback"),
        size: 64,
        usage: wgpu::BufferUsages::MAP_READ | wgpu::BufferUsages::COPY_DST,
        mapped_at_creation: false,
    });
    let mut encoder = device.create_command_encoder(&wgpu::CommandEncoderDescriptor {
        label: Some("readback-enc"),
    });
    encoder.copy_buffer_to_buffer(&mesh.model_uniform_buffer, 0, &staging, 0, 64);
    queue.submit(Some(encoder.finish()));
    let slice = staging.slice(..);
    let (tx, rx) = std::sync::mpsc::channel();
    slice.map_async(wgpu::MapMode::Read, move |r| {
        let _ = tx.send(r);
    });
    device.poll(wgpu::Maintain::Wait);
    rx.recv().expect("map channel").expect("map ok");
    let data = slice.get_mapped_range();
    let mut floats = [0f32; 16];
    for i in 0..16 {
        floats[i] = f32::from_le_bytes(data[i * 4..i * 4 + 4].try_into().unwrap());
    }
    drop(data);
    staging.unmap();
    glam::Mat4::from_cols_array(&floats)
}

fn mat_near(a: glam::Mat4, b: glam::Mat4) -> bool {
    a.to_cols_array()
        .iter()
        .zip(b.to_cols_array().iter())
        .all(|(x, y)| (x - y).abs() < 1e-3)
}

/// 断絶 3 の回帰: アニメーション静的物として登録した NIF の
/// NiTriStrips 形状が剛体従属に登録され、PlayGroup と同じ手順
/// (`from_nif_sequence` + `set_animation`) で起動したシーケンスに
/// 従ってモデル行列が実際に動き続けること。
#[test]
fn animated_static_rigid_meshes_follow_the_sequence() {
    let Some(nif) = load_gatehouse() else {
        eprintln!("gatehouse.nif が無いためスキップ");
        return;
    };
    let Some((device, queue)) = headless_device() else {
        eprintln!("GPU アダプタが無いためスキップ");
        return;
    };
    let context =
        fo3_render::pipeline::RenderContext::new(&device, wgpu::TextureFormat::Rgba8UnormSrgb);
    let nif = Arc::new(nif);
    let mut vfs = fo3_vfs::VfsManager::new();
    let mut tex_cache = std::collections::HashMap::new();
    let mut scene = fo3_render::scene::RenderScene {
        meshes: Vec::new(),
        collision_meshes: Vec::new(),
        bounds_center: glam::Vec3::ZERO,
        bounds_radius: 0.0,
        anim_skin_meshes: Vec::new(),
        anim_rigid_meshes: Vec::new(),
        actors: Vec::new(),
        refr_mesh_ranges: Vec::new(),
        particle_systems: Vec::new(),
        nif_lights: Vec::new(),
        decals: Vec::new(),
        nif_ambient: Vec::new(),
    };
    let actor_idx = scene.add_animated_static(
        &device,
        &queue,
        &context,
        &mut vfs,
        0x0000F001,
        0,
        "gatehouse.nif",
        &fo3_gamebryo_core::NiTransform::default(),
        nif.clone(),
        None,
        &mut tex_cache,
        None,
    );

    // 剛体従属の登録: gear01 ノード配下の形状が登録されていること
    let gear_rigid = scene.actors[actor_idx]
        .anim_rigid_meshes
        .iter()
        .find(|r| r.bone_name == "gear01")
        .cloned()
        .expect("gear01 の剛体従属が登録されている (NiTriStrips 登録)");
    let gear_mesh_idx = gear_rigid.mesh_index;
    let base_world = scene.meshes[gear_mesh_idx].base_world;

    // 読み戻し用にモデル Uniform バッファを COPY_SRC 付きへ差し替える
    // (本番バッファは UNIFORM | COPY_DST のみで、コピー元になれない。
    // 2026-12-16 アニメーション静的物レーンで lavapipe 実測: 差し替え
    // 無しでは読み戻しコピーが Validation Error で落ち、テスト自体が
    // GPU 環境で実行不能だった)。
    {
        let size = scene.meshes[gear_mesh_idx].model_uniform_buffer.size();
        let new_buf = device.create_buffer(&wgpu::BufferDescriptor {
            label: Some("test-model-uniform"),
            size,
            usage: wgpu::BufferUsages::UNIFORM
                | wgpu::BufferUsages::COPY_DST
                | wgpu::BufferUsages::COPY_SRC,
            mapped_at_creation: false,
        });
        let bg = device.create_bind_group(&wgpu::BindGroupDescriptor {
            label: Some("test-model-bg"),
            layout: &context.model_bind_group_layout,
            entries: &[wgpu::BindGroupEntry {
                binding: 0,
                resource: new_buf.as_entire_binding(),
            }],
        });
        scene.meshes[gear_mesh_idx].model_uniform_buffer = new_buf;
        scene.meshes[gear_mesh_idx].model_bind_group = bg;
    }

    // PlayGroup と同じ手順で Forward を起動する
    let clip = AnimationClip::from_nif_sequence(&nif, "Forward").expect("Forward clip");
    scene.actors[actor_idx].set_animation(nif.clone(), Arc::new(clip));

    // 数秒進めるとモデル行列がバインドポーズから動き、動き続ける
    for _ in 0..20 {
        scene.update_actors(0.1, &device, &queue);
    }
    let m_t2 = read_model_matrix(&device, &queue, &scene.meshes[gear_mesh_idx]);
    assert!(
        !mat_near(m_t2, base_world),
        "gear メッシュのモデル行列がバインドポーズから動いていない"
    );
    for _ in 0..30 {
        scene.update_actors(0.1, &device, &queue);
    }
    let m_t5 = read_model_matrix(&device, &queue, &scene.meshes[gear_mesh_idx]);
    assert!(
        !mat_near(m_t5, m_t2),
        "gear メッシュのモデル行列が時間で変化し続けていない"
    );
}
