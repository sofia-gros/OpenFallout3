//! Dad (James) の右手欠落の回帰テスト (実機所見 2026-12-17 #7)。
//!
//! 原典のバイペッド装備は左右の手が独立スロット (ARMO の BMDT
//! バイペッドフラグ FO3_LEFT_HAND=0x08 / FO3_RIGHT_HAND=0x10)。
//! CG01 以降の Dad は左手のみの装備 PipBoyGlove (0x00025B83,
//! flags=0x00000008) を所持する。旧実装は手装備を 1 スロットで
//! 解決していたため、左手装備があると両手の素手が部位列から落ち、
//! 右手メッシュが生成されなかった。
//!
//! 本テストは実データ (ESM/BSA) で次を固定する:
//! - 部位列合成規則 (単体): 左手装備のみ → 右素手が残る
//! - 装備解決 (実データ): CG01Dad の左手 = PipBoyGlove、右手 = 装備なし
//! - アクター構築 (実データ + SwiftShader): CG01Dad に RightHand
//!   メッシュと PipBoyGlove メッシュが両方生成される

use std::path::Path;
use std::sync::Arc;

use fo3_bsa::BsaArchive;
use fo3_esm::{EsmMasterContext, FormId, LoadOrder, RefrRecord};
use fo3_gamebryo_core::NiTransform;
use fo3_render::{NifCache, RenderContext, RenderScene};
use fo3_vfs::VfsManager;

use fo3_engine::loader::{build_scene_actors, try_resolve_actor};
use fo3_engine::renderer_backend::RendererBackend;
use fo3_engine::types::get_actor_part_paths;

const ESM_DIR: &str = "/home/hatch/workspace/openfallout3/p12-6-scratch/esm";
const MESHES_BSA: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Meshes.bsa";
const TEXTURES_BSA: &str = "/home/hatch/workspace/openfallout3/game-data/Fallout - Textures.bsa";

const CG00_DAD: FormId = FormId(0x000290A6);
const CG01_DAD: FormId = FormId(0x0002EA46);

fn data_available() -> bool {
    Path::new(ESM_DIR).exists() && Path::new(MESHES_BSA).exists()
}

fn load_master() -> EsmMasterContext {
    let order = LoadOrder::discover(Path::new(ESM_DIR)).expect("load order");
    EsmMasterContext::load_from_load_order(&order).expect("load master")
}

fn fake_refr(form_id: u32, base: FormId) -> RefrRecord {
    RefrRecord {
        record_type: fo3_esm::FourCC(*b"ACHR"),
        form_id: FormId(form_id),
        record_flags: 0,
        edid: String::new(),
        base_object: base,
        position: [0.0; 3],
        rotation: [0.0; 3],
        scale: 1.0,
        teleport: None,
        lock: None,
        enable_parent: None,
        is_map_marker: false,
        map_marker_type: None,
        owner: None,
        faction_rank: None,
        count: 1,
        script: None,
        primitive: None,
        lod_data: None,
        linked_ref: None,
        encounter_zone: None,
        leveled_seed: None,
        unknown_subrecords: Vec::new(),
    }
}

/// 部位列合成の規則 (データ不要の単体検証)。
#[test]
fn part_paths_keep_ungeared_hand() {
    let body = "meshes\\characters\\_male\\upperbody.nif";
    // 装備なし: 両素手
    let parts = get_actor_part_paths(false, FormId(0), None, body, None, None, None, None, None, false);
    assert!(parts.iter().any(|p| p.ends_with("righthand.nif")));
    assert!(parts.iter().any(|p| p.ends_with("lefthand.nif")));
    // 左手装備のみ: 右素手が残り、左素手は装備へ置き換わる
    let glove = "characters\\_male\\lefthandpipboyglove.nif";
    let parts = get_actor_part_paths(
        false,
        FormId(0),
        None,
        body,
        None,
        Some(glove),
        None,
        None,
        None,
        false,
    );
    assert!(
        parts.iter().any(|p| p.ends_with("righthand.nif")),
        "左手装備で右素手が落ちた: {parts:?}"
    );
    assert!(parts.iter().any(|p| p == glove));
    assert!(!parts.iter().any(|p| p.ends_with("lefthand.nif")));
    // 両手同一モデルの装備: 1 回だけ追加され、素手は両方落ちる
    let gauntlet = "armor\\gauntlet.nif";
    let parts = get_actor_part_paths(
        false,
        FormId(0),
        None,
        body,
        None,
        Some(gauntlet),
        Some(gauntlet),
        None,
        None,
        false,
    );
    assert_eq!(parts.iter().filter(|p| *p == gauntlet).count(), 1);
    assert!(!parts.iter().any(|p| p.ends_with("righthand.nif")));
    assert!(!parts.iter().any(|p| p.ends_with("lefthand.nif")));
}

/// 実データ: Dad の手装備解決が左右別になること。
#[test]
fn dad_hand_gear_resolves_per_side() {
    if !data_available() {
        eprintln!("実データが無いためスキップ");
        return;
    }
    let master = load_master();
    // CG00 (出生): 手装備なし → 両側とも素手解決
    let cg00 = try_resolve_actor(&fake_refr(0x000290A7, CG00_DAD), &master, NiTransform::default(), 0)
        .expect("CG00Dad spawn");
    assert_eq!(cg00.left_hand_gear_model, None);
    assert_eq!(cg00.right_hand_gear_model, None);
    // CG01 (プレイペン): PipBoyGlove は左手のみ。右手は装備なし (= 素手)
    let cg01 = try_resolve_actor(&fake_refr(0x0002EA47, CG01_DAD), &master, NiTransform::default(), 0)
        .expect("CG01Dad spawn");
    assert_eq!(
        cg01.left_hand_gear_model.as_deref(),
        Some("Characters\\_Male\\LeftHandPipboyGlove.NIF")
    );
    assert_eq!(cg01.right_hand_gear_model, None);
}

/// 最小ブロッカー (imagespace_fallback_test と同じパターン)。
fn block_on<F: std::future::Future>(fut: F) -> F::Output {
    use std::task::{Context, Poll, Wake};
    struct NopWaker;
    impl Wake for NopWaker {
        fn wake(self: Arc<Self>) {}
        fn wake_by_ref(self: &Arc<Self>) {}
    }
    let waker = std::task::Waker::from(Arc::new(NopWaker));
    let mut cx = Context::from_waker(&waker);
    let mut fut = Box::pin(fut);
    loop {
        match fut.as_mut().poll(&mut cx) {
            Poll::Ready(v) => return v,
            Poll::Pending => std::thread::yield_now(),
        }
    }
}

fn empty_scene() -> RenderScene {
    RenderScene {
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
    }
}

/// 実データ + 本番 build_scene_actors: 両 Dad に両手のメッシュが生成される。
#[test]
fn dad_build_has_both_hands() {
    if !data_available() {
        eprintln!("実データが無いためスキップ");
        return;
    }
    let instance = wgpu::Instance::default();
    let Some(adapter) = block_on(instance.request_adapter(&wgpu::RequestAdapterOptions {
        power_preference: wgpu::PowerPreference::LowPower,
        force_fallback_adapter: true,
        compatible_surface: None,
    })) else {
        eprintln!("アダプタが無いためスキップ");
        return;
    };
    let features = adapter.features();
    let Ok((device, queue)) = block_on(adapter.request_device(
        &wgpu::DeviceDescriptor {
            label: Some("dad-hand-regression"),
            required_features: features,
            required_limits: wgpu::Limits::default(),
            memory_hints: Default::default(),
        },
        None,
    )) else {
        eprintln!("デバイスが無いためスキップ");
        return;
    };
    let context = RenderContext::new(&device, wgpu::TextureFormat::Rgba16Float);
    let master = load_master();
    let mut vfs = VfsManager::new();
    vfs.add_bsa(BsaArchive::open(MESHES_BSA).expect("meshes bsa"));
    vfs.add_bsa(BsaArchive::open(TEXTURES_BSA).expect("textures bsa"));
    let mut nif_cache = NifCache::new();

    for (base, refr_id) in [(CG01_DAD, 0x0002EA47u32), (CG00_DAD, 0x000290A7)] {
        let spawn = try_resolve_actor(&fake_refr(refr_id, base), &master, NiTransform::default(), 0)
            .expect("spawn");
        let mut scene = empty_scene();
        let backend: &mut dyn RendererBackend = &mut scene;
        build_scene_actors(
            &device,
            &queue,
            &context,
            backend,
            &[spawn],
            &mut vfs,
            &master,
            &mut nif_cache,
        );
        assert_eq!(scene.actors.len(), 1, "アクターが構築されていない");
        let has = |pat: &str| scene.meshes.iter().any(|m| m.name.contains(pat));
        assert!(has("RightHand"), "{:08X}: 右手メッシュが無い", base.0);
        if base == CG01_DAD {
            assert!(has("LeftHandPipBoyGlove"), "CG01Dad: 左手グローブが無い");
        } else {
            assert!(has("LeftHand:"), "CG00Dad: 左手メッシュが無い");
        }
    }
}
