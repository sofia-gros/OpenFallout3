
fn mode_anim(args: &[String]) -> i32 {
    // anim <data dir>
    // Phase 12-B differential verification over the real corpus:
    //  - every KF: parse, evaluate poses at 33 time points per sequence;
    //    all overrides finite, quat lengths sane; continuity maxima reported
    //  - per-interpolator-type override coverage in sequences
    //  - creature skinning: vertices actually move between two poses
    //  - NiVisController / morph / path evaluation on real NIFs
    //  - BSSegmentedTriShape skin_instance census over ALL files
    use fo3_render::animation::*;
    use std::collections::BTreeMap;
    if args.is_empty() {
        eprintln!("anim mode: need <data dir>");
        return 2;
    }
    let data = args[0].clone();
    let p = std::path::Path::new(&data);
    let mut bsa_paths: Vec<String> = Vec::new();
    if p.is_dir() {
        let mut names: Vec<_> = fs::read_dir(p)
            .expect("read data dir")
            .filter_map(|e| e.ok())
            .map(|e| e.path())
            .filter(|x| x.extension().map(|e| e.eq_ignore_ascii_case("bsa")).unwrap_or(false))
            .collect();
        names.sort();
        bsa_paths.extend(names.iter().map(|x| x.to_string_lossy().to_string()));
    }

    let mut kf_files = 0u64;
    let mut kf_parse_fail: Vec<String> = Vec::new();
    let mut sequences = 0u64;
    let mut nonfinite = 0u64;
    let mut bad_quat = 0u64;
    let mut override_coverage: BTreeMap<String, u64> = BTreeMap::new();
    let mut channels_total = 0u64;
    let mut channels_silent = 0u64;
    let mut max_trans_step = 0.0f32;
    let mut max_rot_step = 0.0f32;
    let mut large_steps = 0u64;
    // skinning motion check
    let mut skin_meshes_checked = 0u64;
    let mut skin_meshes_moved = 0u64;
    let mut skin_max_displacement = 0.0f32;
    // nif controllers
    let mut vis_ctlrs = 0u64;
    let mut vis_switching = 0u64;
    let mut vis_all_some = 0u64;
    let mut morph_ctlrs = 0u64;
    let mut morph_applied = 0u64;
    let mut path_interps = 0u64;
    let mut path_finite = 0u64;
    let mut path_max_step = 0.0f32;
    let mut path_flags: BTreeMap<String, u64> = BTreeMap::new();
    let mut morph_relative: BTreeMap<String, u64> = BTreeMap::new();
    let mut seg_total = 0u64;
    let mut seg_skinned = 0u64;

    for bsa_path in &bsa_paths {
        let archive = match fo3_bsa::BsaArchive::open(bsa_path) {
            Ok(a) => a,
            Err(e) => {
                eprintln!("cannot open {bsa_path}: {e}");
                continue;
            }
        };
        // skeleton bytes per directory (for bone-name consistency)
        let mut skeletons: std::collections::HashMap<String, Vec<u8>> = Default::default();
        for (name, _folder, file) in archive.iter_files() {
            let lower = name.to_lowercase();
            if lower.ends_with("skeleton.nif") || lower.ends_with("skeletonbeast.nif") {
                if let Ok(bytes) = archive.extract(file) {
                    let dir = lower.rsplit_once('\\').map(|(d, _)| d.to_string()).unwrap_or_default();
                    skeletons.insert(dir, bytes);
                }
            }
        }
        let mut skeleton_nodes: std::collections::HashMap<String, std::collections::HashSet<String>> =
            Default::default();
        for (dir, bytes) in &skeletons {
            if let Ok(skf) = fo3_nif::NifFile::read(&bytes[..]) {
                let mut names = std::collections::HashSet::new();
                for b in &skf.blocks {
                    let av = match b {
                        fo3_nif::NifBlock::NiNode(n) => Some(&n.av),
                        fo3_nif::NifBlock::NiTriShape(s) => Some(&s.geom.av),
                        _ => None,
                    };
                    if let Some(av) = av {
                        if let Some(n) = skf.get_string(av.net.name_index as u32) {
                            names.insert(n.to_string());
                        }
                    }
                }
                skeleton_nodes.insert(dir.clone(), names);
            }
        }
        let mut bone_miss: BTreeMap<String, u64> = BTreeMap::new();

        for (name, _folder, file) in archive.iter_files() {
            let lower = name.to_lowercase();
            let is_kf = lower.ends_with(".kf");
            let is_nif = lower.ends_with(".nif");
            if !is_kf && !is_nif {
                continue;
            }
            let Ok(bytes) = archive.extract(file) else { continue };
            let Ok(nif) = fo3_nif::NifFile::read(&bytes[..]) else {
                if is_kf {
                    kf_parse_fail.push(name.clone());
                }
                continue;
            };
            // segmented census (all files, all BSAs)
            for b in &nif.blocks {
                if let fo3_nif::NifBlock::BSSegmentedTriShape(g) = b {
                    seg_total += 1;
                    if g.geom.skin_instance >= 0 {
                        seg_skinned += 1;
                    }
                }
                if let fo3_nif::NifBlock::NiMorphData(d) = b {
                    *morph_relative.entry(format!("{}", d.relative_targets)).or_default() += 1;
                }
                if let fo3_nif::NifBlock::NiPathInterpolator(pi) = b {
                    *path_flags.entry(format!("0x{:04x}", pi.flags)).or_default() += 1;
                }
            }
            if is_nif {
                // controllers on NIFs
                for b in &nif.blocks {
                    match b {
                        fo3_nif::NifBlock::NiVisController(c) => {
                            vis_ctlrs += 1;
                            let mut vals: Vec<bool> = Vec::new();
                            let mut all_some = true;
                            for i in 0..16 {
                                let t = c.ctlr.ctlr.start_time
                                    + (c.ctlr.ctlr.stop_time - c.ctlr.ctlr.start_time)
                                        * (i as f32 / 15.0);
                                let lt = controller_local_time(&c.ctlr.ctlr, t);
                                match sample_bool_interpolator(&nif, c.ctlr.interpolator, lt) {
                                    Some(v) => vals.push(v),
                                    None => all_some = false,
                                }
                            }
                            if all_some {
                                vis_all_some += 1;
                            }
                            if vals.iter().any(|v| *v) && vals.iter().any(|v| !*v) {
                                vis_switching += 1;
                            }
                        }
                        fo3_nif::NifBlock::NiGeomMorpherController(_) => {
                            morph_ctlrs += 1;
                        }
                        fo3_nif::NifBlock::NiPathInterpolator(pi) => {
                            path_interps += 1;
                            let mut prev: Option<glam::Vec3> = None;
                            let mut finite = true;
                            for i in 0..16 {
                                let t = i as f32 / 15.0 * 4.0;
                                match sample_path_position(&nif, pi, t) {
                                    Some(pos) => {
                                        if !pos.is_finite() {
                                            finite = false;
                                        }
                                        if let Some(pr) = prev {
                                            path_max_step = path_max_step.max(pos.distance(pr));
                                        }
                                        prev = Some(pos);
                                    }
                                    None => finite = false,
                                }
                            }
                            if finite {
                                path_finite += 1;
                            }
                        }
                        _ => {}
                    }
                }
                // morph application check
                for (idx, b) in nif.blocks.iter().enumerate() {
                    if let fo3_nif::NifBlock::NiGeomMorpherController(c) = b {
                        if let Some(weights) = evaluate_morph_weights(&nif, idx as i32, 0.5) {
                            if let Some(fo3_nif::NifBlock::NiMorphData(d)) =
                                nif.blocks.get(c.data as usize)
                            {
                                if let Some(verts) =
                                    apply_morph_targets(d, &weights, d.num_vertices as usize)
                                {
                                    if verts.iter().all(|v| v.iter().all(|x| x.is_finite())) {
                                        morph_applied += 1;
                                    } else {
                                        nonfinite += 1;
                                    }
                                }
                            }
                        }
                    }
                }
                // skinning motion: first skinned mesh of this file, posed by a
                // same-directory KF when one is found later is complex; instead
                // pose with any sequence stored in this NIF itself or skip.
                continue;
            }
            // KF evaluation
            kf_files += 1;
            let dir = lower.rsplit_once('\\').map(|(d, _)| d.to_string()).unwrap_or_default();
            let skel_names = skeleton_nodes.get(&dir).or_else(|| {
                // idleanims etc. live one level below the skeleton dir
                let parent = dir.rsplit_once('\\').map(|(d, _)| d.to_string()).unwrap_or_default();
                skeleton_nodes.get(&parent)
            });
            for b in &nif.blocks {
                let fo3_nif::NifBlock::NiControllerSequence(seq) = b else { continue };
                sequences += 1;
                let Some(clip) = AnimationClip::from_controller_sequence(&nif, seq) else {
                    continue;
                };
                let (t0, t1) = (seq.start_time, seq.stop_time);
                let mut prev_pose: Option<std::collections::HashMap<String, BoneTransformOverride>> = None;
                for i in 0..33 {
                    let t = if t1 > t0 {
                        t0 + (t1 - t0) * (i as f32 / 32.0)
                    } else {
                        t0
                    };
                    let mut pose = SkeletonPose::default();
                    apply_pose(&nif, &mut pose, t);
                    for (bone, ov) in &pose.overrides {
                        if let Some(tr) = ov.translation {
                            if !tr.is_finite() {
                                nonfinite += 1;
                            }
                        }
                        if let Some(q) = ov.rotation {
                            if !q.is_finite() {
                                nonfinite += 1;
                            }
                            let len = q.length();
                            if !(0.9..=1.1).contains(&len) {
                                bad_quat += 1;
                            }
                        }
                        if let Some(s) = ov.scale {
                            if !s.is_finite() {
                                nonfinite += 1;
                            }
                        }
                        if let Some(prev) = &prev_pose {
                            if let Some(pov) = prev.get(bone) {
                                if let (Some(a), Some(b2)) = (pov.translation, ov.translation) {
                                    let d = a.distance(b2);
                                    max_trans_step = max_trans_step.max(d);
                                    if d > 5.0 {
                                        large_steps += 1;
                                    }
                                }
                                if let (Some(a), Some(b2)) = (pov.rotation, ov.rotation) {
                                    let dot = a.dot(b2).abs().min(1.0);
                                    let ang = 2.0 * dot.acos();
                                    max_rot_step = max_rot_step.max(ang);
                                    if ang > 1.0 {
                                        large_steps += 1;
                                    }
                                }
                            }
                        }
                    }
                    prev_pose = Some(pose.overrides.clone());
                }
                // coverage: which channels produce overrides at mid time
                let mut pose = SkeletonPose::default();
                apply_pose(&nif, &mut pose, (t0 + t1) * 0.5);
                for (bone_name, ch) in &clip.channels {
                    channels_total += 1;
                    let type_name = if ch.interpolator_index >= 0 {
                        match nif.blocks.get(ch.interpolator_index as usize) {
                            Some(fo3_nif::NifBlock::NiTransformInterpolator(_)) => "NiTransformInterpolator",
                            Some(fo3_nif::NifBlock::NiBSplineCompTransformInterpolator(_)) => "NiBSplineCompTransformInterpolator",
                            Some(fo3_nif::NifBlock::NiBSplineTransformInterpolator(_)) => "NiBSplineTransformInterpolator",
                            Some(fo3_nif::NifBlock::NiPathInterpolator(_)) => "NiPathInterpolator",
                            Some(fo3_nif::NifBlock::BSTreadTransfInterpolator(_)) => "BSTreadTransfInterpolator",
                            Some(_) => "other",
                            None => "oob",
                        }
                    } else {
                        "none"
                    };
                    if pose.overrides.contains_key(bone_name) {
                        *override_coverage.entry(type_name.to_string()).or_default() += 1;
                    } else {
                        channels_silent += 1;
                        *override_coverage.entry(format!("{type_name} (silent)")).or_default() += 1;
                    }
                    if let Some(names) = skel_names {
                        if !names.contains(bone_name) {
                            *bone_miss.entry(bone_name.clone()).or_default() += 1;
                        }
                    }
                }
            }
        }
        if !bone_miss.is_empty() {
            println!(
                "bone names not in skeleton ({}): {:?}",
                bone_miss.len(),
                bone_miss.iter().take(10).collect::<Vec<_>>()
            );
        }
        // skinning motion check per creature directory of this BSA
        for (dir, skel_bytes) in &skeletons {
            let Ok(skel) = fo3_nif::NifFile::read(&skel_bytes[..]) else { continue };
            // find first KF in dir (or subdir) with a sequence
            let mut kf_nif: Option<fo3_nif::NifFile> = None;
            for (name, _folder, file) in archive.iter_files() {
                let lower = name.to_lowercase();
                if lower.starts_with(dir.as_str()) && lower.ends_with(".kf") {
                    if let Ok(bytes) = archive.extract(file) {
                        if let Ok(k) = fo3_nif::NifFile::read(&bytes[..]) {
                            if k.blocks.iter().any(|b| matches!(b, fo3_nif::NifBlock::NiControllerSequence(_))) {
                                kf_nif = Some(k);
                                break;
                            }
                        }
                    }
                }
            }
            let Some(kf) = kf_nif else { continue };
            let seq = kf.blocks.iter().find_map(|b| match b {
                fo3_nif::NifBlock::NiControllerSequence(s) => Some(s),
                _ => None,
            }).unwrap();
            let (ta, tb) = (seq.start_time, (seq.start_time + seq.stop_time) * 0.5);
            // find first skinned mesh in any NIF of the dir
            'mesh_search: for (name, _folder, file) in archive.iter_files() {
                let lower = name.to_lowercase();
                if !lower.starts_with(dir.as_str()) || !lower.ends_with(".nif") {
                    continue;
                }
                let Ok(bytes) = archive.extract(file) else { continue };
                let Ok(mesh) = fo3_nif::NifFile::read(&bytes[..]) else { continue };
                for b in &mesh.blocks {
                    let fo3_nif::NifBlock::NiTriShape(shape) = b else { continue };
                    if shape.geom.skin_instance < 0 {
                        continue;
                    }
                    let Some(fo3_nif::NifBlock::NiSkinInstance(inst)) =
                        mesh.blocks.get(shape.geom.skin_instance as usize)
                    else {
                        continue;
                    };
                    let Some(fo3_nif::NifBlock::NiTriShapeData(geo)) =
                        mesh.blocks.get(shape.geom.data as usize)
                    else {
                        continue;
                    };
                    skin_meshes_checked += 1;
                    let skin_at = |t: f32| {
                        let mut pose = SkeletonPose::default();
                        apply_pose(&kf, &mut pose, t);
                        let mut map: std::collections::HashMap<i32, glam::Mat4> = Default::default();
                        fo3_render::scene::bones::recompute_bone_world_map_with_pose(&mesh, &pose, &mut map);
                        let slice: Vec<glam::Mat4> = inst
                            .bones
                            .iter()
                            .map(|bi| map.get(bi).copied().unwrap_or(glam::Mat4::IDENTITY))
                            .collect();
                        fo3_render::skinning::apply_skinning_cpu_with_bones(geo, inst, &mesh, Some(&slice))
                    };
                    if let (Some((va, _)), Some((vb, _))) = (skin_at(ta), skin_at(tb)) {
                        let mut moved = 0u64;
                        let mut maxd = 0.0f32;
                        for (x, y) in va.iter().zip(vb.iter()) {
                            let d = glam::Vec3::from_array(*x).distance(glam::Vec3::from_array(*y));
                            if d > 0.01 {
                                moved += 1;
                            }
                            maxd = maxd.max(d);
                        }
                        skin_max_displacement = skin_max_displacement.max(maxd);
                        if moved > 0 {
                            skin_meshes_moved += 1;
                        }
                    }
                    break 'mesh_search;
                }
            }
            let _ = skel;
        }
    }

    println!("kf files evaluated: {kf_files}");
    println!("kf parse failures ({}): {:?}", kf_parse_fail.len(), kf_parse_fail.iter().take(10).collect::<Vec<_>>());
    println!("sequences evaluated: {sequences}");
    println!("non-finite override components: {nonfinite}");
    println!("bad quat lengths (outside 0.9..1.1): {bad_quat}");
    println!("channels total: {channels_total}, silent at mid-time: {channels_silent}");
    println!("override coverage by interpolator type: {override_coverage:?}");
    println!("max translation step (1/32 span): {max_trans_step}");
    println!("max rotation step (rad): {max_rot_step}");
    println!("large steps (>5 units or >1 rad): {large_steps}");
    println!("skin meshes checked: {skin_meshes_checked}, with vertex motion: {skin_meshes_moved}, max displacement: {skin_max_displacement}");
    println!("vis controllers: {vis_ctlrs}, fully evaluated: {vis_all_some}, switching: {vis_switching}");
    println!("morph controllers: {morph_ctlrs}, applied ok: {morph_applied}, relative_targets tally: {morph_relative:?}");
    println!("path interpolators in NIFs: {path_interps}, finite at 16 samples: {path_finite}, max step: {path_max_step}, flags tally: {path_flags:?}");
    println!("segmented shapes total: {seg_total}, with skin_instance: {seg_skinned}");
    if nonfinite > 0 {
        1
    } else {
        0
    }
}
