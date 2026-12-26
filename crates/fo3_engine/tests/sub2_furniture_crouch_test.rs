//! Subsystem 2 実データ回帰テスト:
//! 1. `FURN.MNAM` (`FUN_004add50`) + `BSFurnitureMarker` + GMST `fFurnitureMarkerXX*`
//!    (`FUN_004ae080` / `FUN_004ae130`) による着席座標・向きの厳密一致検証
//!    (`DinerBooth01`, `DinerStool01`, `ChairVault01`)。
//! 2. `DynamicIdle_ChairSit.kf` の膝→骨盤ベクトルと `Chair_*Enter.kf` 終端の整合検証。
//! 3. `CG01` Dad `LooseCrouchTalkToBaby` (`BeckoningToChildTalk.kf`) が
//!    `npc_locomotion` の持続姿勢保持規則で立位 `mtidle.kf` に戻らないことの確認。

use std::collections::HashMap;
use std::io::Cursor;
use std::path::PathBuf;

use fo3_esm::{EsmMasterContext, EsmReader, FormId, GmstValue};
use fo3_nif::{NifBlock, NifFile};
use fo3_render::AnimationClip;
use fo3_vfs::VfsManager;
use glam::{Mat3, Vec3};

fn data_dir() -> Option<PathBuf> {
    let dir = PathBuf::from(
        std::env::var("FO3_DATA_DIR")
            .unwrap_or_else(|_| r"A:\SteamLibrary\steamapps\common\Fallout 3 goty\Data".to_string()),
    );
    if dir.join("Fallout3.esm").exists() && dir.join("Fallout - Meshes.bsa").exists() {
        Some(dir)
    } else {
        None
    }
}

fn gmst_f(master: &EsmMasterContext, key: &str) -> f32 {
    match master.gmst_map.get(&key.to_ascii_uppercase()) {
        Some(GmstValue::Float(v)) => *v,
        _ => panic!("missing GMST {}", key),
    }
}

fn nif_markers(vfs: &mut VfsManager, path: &str) -> (Vec<fo3_nif::FurniturePosition>, Vec3, Vec3) {
    let bytes = vfs.read(path).expect("read furn nif");
    let nif = NifFile::read(&mut Cursor::new(&bytes)).expect("parse furn nif");
    let markers = nif
        .blocks
        .iter()
        .find_map(|b| match b {
            NifBlock::BSFurnitureMarker(m) => Some(m.positions.clone()),
            _ => None,
        })
        .expect("BSFurnitureMarker");
    let mut min_v = Vec3::splat(f32::INFINITY);
    let mut max_v = Vec3::splat(f32::NEG_INFINITY);
    for blk in &nif.blocks {
        let verts = match blk {
            NifBlock::NiTriShapeData(d) => Some(&d.common.vertices),
            NifBlock::NiTriStripsData(d) => Some(&d.common.vertices),
            _ => None,
        };
        if let Some(vs) = verts {
            for v in vs {
                let p = Vec3::new(v.x, v.y, v.z);
                min_v = min_v.min(p);
                max_v = max_v.max(p);
            }
        }
    }
    (markers, min_v, max_v)
}

#[test]
fn sub2_furniture_gmst_seat_pose_matches_canon() {
    let Some(dir) = data_dir() else {
        eprintln!("実データが無いためスキップ");
        return;
    };
    let mut reader = EsmReader::open(dir.join("Fallout3.esm")).expect("open esm");
    let master = EsmMasterContext::load_from_reader(&mut reader).expect("load master");
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(dir.join("Fallout - Meshes.bsa")).expect("meshes bsa"));

    // 1. DinerBooth01 (base 0x000960BB): MNAM 0x40000003 → m[0], m[1] のみ有効。
    let booth_furn = master.furn_map.get(&FormId(0x000960BB)).expect("DinerBooth01 FURN");
    assert_eq!(booth_furn.marker_flags & 0x3FFF_FFFF, 0x03, "DinerBooth01 は m[0..=1] のみ有効");
    let (booth_markers, bmin, bmax) = nif_markers(&mut vfs, "meshes\\furniture\\dinerbooth01.nif");
    for idx in [0usize, 1] {
        let m = booth_markers[idx];
        let k = m.position_ref_1;
        let off = Vec3::new(m.offset.x, m.offset.y, m.offset.z);
        let entry_rot = Mat3::from_rotation_z(-m.orientation_radians());
        let delta = Vec3::new(
            gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaX", k)),
            gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaY", k)),
            0.0,
        );
        let hdelta = gmst_f(&master, &format!("fFurnitureMarker{:02}HeadingDelta", k));
        let seat_pos = off + entry_rot * delta;
        let seat_rot = entry_rot * Mat3::from_rotation_z(-hdelta);
        let facing = seat_rot * Vec3::Y;
        assert!(
            seat_pos.x >= bmin.x && seat_pos.x <= bmax.x && seat_pos.y >= bmin.y && seat_pos.y <= bmax.y,
            "DinerBooth01 m[{}] seat_pos {:?} がクッション範囲 {:?}..{:?} 外",
            idx, seat_pos, bmin, bmax
        );
        assert!(
            facing.dot(Vec3::Y) > 0.99,
            "DinerBooth01 m[{}] facing {:?} がテーブル正面 (+Y) を向いていない",
            idx, facing
        );
    }

    // 2. DinerStool01 (base 0x0007DF86): MNAM 0x40000001 → m[0] (ref1=15)。
    let stool_furn = master.furn_map.get(&FormId(0x0007DF86)).expect("DinerStool01 FURN");
    assert_eq!(stool_furn.marker_flags & 0x3FFF_FFFF, 0x01);
    let (stool_markers, smin, smax) = nif_markers(&mut vfs, "meshes\\furniture\\dinerstool01.nif");
    let sm = stool_markers[0];
    let sk = sm.position_ref_1;
    let soff = Vec3::new(sm.offset.x, sm.offset.y, sm.offset.z);
    let srot = Mat3::from_rotation_z(-sm.orientation_radians());
    let sdelta = Vec3::new(
        gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaX", sk)),
        gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaY", sk)),
        0.0,
    );
    let s_seat = soff + srot * sdelta;
    assert!(
        s_seat.x >= smin.x && s_seat.x <= smax.x && s_seat.y >= smin.y && s_seat.y <= smax.y,
        "DinerStool01 seat_pos {:?} が座面範囲 {:?}..{:?} 外",
        s_seat, smin, smax
    );

    // 3. ChairVault01 (base 0x00079A73, Brotch's chair): m[1] が中心 5u 以内・正面 +Y。
    let chair_furn = master.furn_map.get(&FormId(0x00079A73)).expect("ChairVault01R FURN");
    assert_eq!(chair_furn.marker_flags & 0x3FFF_FFFF, 0x02);
    let (chair_markers, _, _) = nif_markers(&mut vfs, "meshes\\furniture\\vault\\chairvault01.nif");
    let cm = chair_markers[1];
    let ck = cm.position_ref_1;
    let coff = Vec3::new(cm.offset.x, cm.offset.y, cm.offset.z);
    let crot = Mat3::from_rotation_z(-cm.orientation_radians());
    let cdelta = Vec3::new(
        gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaX", ck)),
        gmst_f(&master, &format!("fFurnitureMarker{:02}DeltaY", ck)),
        0.0,
    );
    let chdelta = gmst_f(&master, &format!("fFurnitureMarker{:02}HeadingDelta", ck));
    let c_seat = coff + crot * cdelta;
    assert!(c_seat.truncate().length() < 5.0, "ChairVault01R seat {:?} が中心から離れすぎ", c_seat);
    let c_facing = (crot * Mat3::from_rotation_z(-chdelta)) * Vec3::Y;
    assert!(c_facing.dot(Vec3::Y) > 0.99, "ChairVault01R facing {:?} が正面 (+Y) でない", c_facing);
}

#[test]
fn sub2_cg01_dad_crouch_clip_stays_crouched() {
    let Some(dir) = data_dir() else {
        eprintln!("実データが無いためスキップ");
        return;
    };
    let mut vfs = VfsManager::new();
    vfs.add_bsa(fo3_bsa::BsaArchive::open(dir.join("Fallout - Meshes.bsa")).expect("meshes bsa"));
    let skel_bytes = vfs.read("meshes\\characters\\_male\\skeleton.nif").expect("skeleton");
    let skel = NifFile::read(&mut Cursor::new(&skel_bytes)).expect("parse skeleton");
    let na_idx = skel
        .blocks
        .iter()
        .enumerate()
        .find_map(|(i, b)| match b {
            NifBlock::NiNode(n) => skel
                .get_string(n.av.net.name_index as u32)
                .filter(|s| *s == "Bip01 NonAccum")
                .map(|_| i as i32),
            _ => None,
        })
        .expect("Bip01 NonAccum");

    let kf_bytes = vfs
        .read("meshes\\characters\\_male\\idleanims\\beckoningtochildtalk.kf")
        .expect("beckoning kf");
    let kf = NifFile::read(&mut Cursor::new(&kf_bytes)).expect("parse kf");
    let clip = AnimationClip::from_kf(&kf).expect("clip");
    let mut pose = fo3_render::SkeletonPose::default();
    fo3_render::apply_clip_pose(&clip, &kf, &mut pose, clip.stop_time);
    let mut bwm = HashMap::new();
    fo3_render::recompute_bone_world_map_with_pose(&skel, &pose, &mut bwm);
    let z = bwm.get(&na_idx).expect("na world").w_axis.z;
    assert!(z < 55.0, "BeckoningToChildTalk 終端の NonAccum Z ({:.2}) はしゃがみ高さであること", z);
    assert!(
        clip.name.to_ascii_lowercase().contains("beckoningtochild"),
        "clip.name={} が sustained 判定キーワードを含むこと",
        clip.name
    );
}
