
/// Phase 12-B probe: animation-data census over the whole corpus.
/// Tallies key/interpolation types actually occurring, segmented-shape skin
/// usage, vis-controller interpolator kinds, and legacy-version files.
fn mode_animprobe(args: &[String]) -> i32 {
    if args.is_empty() {
        eprintln!("animprobe mode: need <data dir>");
        return 2;
    }
    let data = args[0].clone();
    let mut bsa_paths: Vec<String> = Vec::new();
    let p = std::path::Path::new(&data);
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
    use fo3_nif::NifBlock as B;
    let mut rot_types: std::collections::BTreeMap<String, u64> = Default::default();
    let mut grp_types: std::collections::BTreeMap<String, u64> = Default::default();
    let mut seq_interp_types: std::collections::BTreeMap<String, u64> = Default::default();
    let mut vis_interp_types: std::collections::BTreeMap<String, u64> = Default::default();
    let mut seg_total = 0u64;
    let mut seg_skinned = 0u64;
    let mut morph_files: Vec<String> = Vec::new();
    let mut path_files: Vec<String> = Vec::new();
    let mut legacy_files: Vec<String> = Vec::new();
    let mut files = 0u64;
    let type_name = |nif: &fo3_nif::NifFile, idx: i32| -> String {
        if idx < 0 || idx as usize >= nif.header.block_type_indices.len() {
            return "<none>".to_string();
        }
        nif.header
            .block_types
            .get(nif.header.block_type_indices[idx as usize] as usize)
            .cloned()
            .unwrap_or_default()
    };
    for bsa_path in &bsa_paths {
        let mut bsa = match fo3_bsa::BsaArchive::open(bsa_path) {
            Ok(b) => b,
            Err(_) => continue,
        };
        let names: Vec<String> = bsa.list_files().iter().cloned().collect();
        for name in names {
            let l = name.to_lowercase();
            if !l.ends_with(".nif") && !l.ends_with(".kf") {
                continue;
            }
            let bytes = match bsa.extract_file(&name) {
                Ok(b) => b,
                Err(_) => continue,
            };
            // legacy version sniff from the header string line
            if let Some(nl) = bytes.iter().position(|&c| c == b'\n') {
                let hs = String::from_utf8_lossy(&bytes[..nl]).to_string();
                if !hs.contains("20.2.0.7") {
                    legacy_files.push(format!("{name} :: {hs}"));
                    continue;
                }
            }
            let mut cursor = std::io::Cursor::new(&bytes[..]);
            let nif = match fo3_nif::NifFile::read(&mut cursor) {
                Ok(n) => n,
                Err(_) => continue,
            };
            files += 1;
            let mut has_morph = false;
            let mut has_path = false;
            for block in nif.blocks.iter() {
                match block {
                    B::NiTransformData(d) => {
                        *rot_types.entry(format!("{:?}", d.rotation_type)).or_default() += 1;
                        *grp_types.entry(format!("trans {:?}", d.translations.interpolation)).or_default() += 1;
                        *grp_types.entry(format!("scale {:?}", d.scales.interpolation)).or_default() += 1;
                        for (i, g) in d.xyz_rotations.iter().enumerate() {
                            if !g.keys.is_empty() {
                                *grp_types.entry(format!("xyz{i} {:?}", g.interpolation)).or_default() += 1;
                            }
                        }
                    }
                    B::NiFloatData(d) => {
                        *grp_types.entry(format!("floatdata {:?}", d.data.interpolation)).or_default() += 1;
                    }
                    B::NiPosData(d) => {
                        *grp_types.entry(format!("posdata {:?}", d.data.interpolation)).or_default() += 1;
                    }
                    B::NiBoolData(d) => {
                        *grp_types.entry(format!("booldata {:?}", d.data.interpolation)).or_default() += 1;
                    }
                    B::NiControllerSequence(s) => {
                        for cb in &s.controlled_blocks {
                            *seq_interp_types.entry(type_name(&nif, cb.interpolator)).or_default() += 1;
                        }
                    }
                    B::NiVisController(c) => {
                        *vis_interp_types.entry(type_name(&nif, c.ctlr.interpolator)).or_default() += 1;
                    }
                    B::BSSegmentedTriShape(s) => {
                        seg_total += 1;
                        if s.geom.skin_instance >= 0 {
                            seg_skinned += 1;
                        }
                    }
                    B::NiGeomMorpherController(_) => has_morph = true,
                    B::NiPathInterpolator(_) => has_path = true,
                    _ => {}
                }
            }
            if has_morph {
                morph_files.push(name.clone());
            }
            if has_path {
                path_files.push(name.clone());
            }
        }
    }
    println!("files parsed: {files}");
    println!("rotation types: {rot_types:?}");
    println!("key group types: {grp_types:?}");
    println!("sequence controlled-block interpolator types: {seq_interp_types:?}");
    println!("vis controller interpolator types: {vis_interp_types:?}");
    println!("segmented shapes: total {seg_total}, with skin_instance {seg_skinned}");
    println!("morph files ({}): {:?}", morph_files.len(), morph_files);
    println!("path files ({}): {:?}", path_files.len(), path_files);
    println!("legacy files ({}): {:?}", legacy_files.len(), legacy_files);
    0
}
