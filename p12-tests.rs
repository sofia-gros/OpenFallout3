
#[cfg(test)]
mod p12_tests {
    use super::*;
    use fo3_nif::header::{BSStreamHeader, ExportString, NifHeader};
    use fo3_nif::types::{Quaternion, Tbc, Vector3};
    use fo3_nif::{
        InterpBlendItem, Key, KeyGroup, KeyType, MorphTarget, MorphWeight, NiBlendCore,
        NiBlendFloatInterpolator, NiFloatData, NiFloatInterpolator, NiGeomMorpherController,
        NiMorphData, NiTimeController,
    };

    fn empty_kf(blocks: Vec<NifBlock>) -> NifFile {
        NifFile {
            header: NifHeader {
                header_string: "Gamebryo File Format, Version 20.2.0.7\n".to_string(),
                version: 0x14020007,
                endian_type: 1,
                user_version: 11,
                num_blocks: 0,
                bs_header: BSStreamHeader {
                    bs_version: 34,
                    author: ExportString { value: String::new() },
                    process_script: None,
                    export_script: ExportString { value: String::new() },
                },
                block_types: vec![],
                block_type_indices: vec![],
                block_sizes: vec![],
                strings: vec![String::new(), "Bip01".to_string()],
            },
            blocks,
        }
    }

    fn fkey(time: f32, value: f32) -> Key<f32> {
        Key { time, value, forward: None, backward: None, tbc: None }
    }

    #[test]
    fn quadratic_bezier_midpoint() {
        // keys 0->10 over [0,1], forward tangent of k0 = 0, backward of k1 = 10
        // cubic Bezier at 0.5: (0 + 3*0 + 3*10 + 10) / 8 = 5.0
        let mut k0 = fkey(0.0, 0.0);
        k0.forward = Some(0.0);
        let mut k1 = fkey(1.0, 10.0);
        k1.backward = Some(10.0);
        let g = KeyGroup { interpolation: KeyType::Quadratic, keys: vec![k0, k1] };
        assert_eq!(sample_float(&g, 0.0), Some(0.0));
        assert_eq!(sample_float(&g, 1.0), Some(10.0));
        let mid = sample_float(&g, 0.5).unwrap();
        assert!((mid - 5.0).abs() < 1e-5, "mid={mid}");
    }

    #[test]
    fn tbc_hermite_endpoints_and_monotonic() {
        let mk = |time: f32, value: f32| Key {
            time,
            value,
            forward: None,
            backward: None,
            tbc: Some(Tbc { t: 0.0, b: 0.0, c: 0.0 }),
        };
        let g = KeyGroup {
            interpolation: KeyType::Tbc,
            keys: vec![mk(0.0, 0.0), mk(1.0, 1.0), mk(2.0, 2.0)],
        };
        assert_eq!(sample_float(&g, 0.0), Some(0.0));
        assert_eq!(sample_float(&g, 2.0), Some(2.0));
        let mut prev = f32::MIN;
        for i in 0..=20 {
            let v = sample_float(&g, i as f32 / 10.0).unwrap();
            assert!(v.is_finite());
            assert!(v >= prev - 1e-6, "not monotonic at {i}: {v} < {prev}");
            prev = v;
        }
    }

    #[test]
    fn const_float_returns_segment_start() {
        let g = KeyGroup {
            interpolation: KeyType::Const,
            keys: vec![fkey(0.0, 3.0), fkey(1.0, 7.0)],
        };
        assert_eq!(sample_float(&g, 0.5), Some(3.0));
        assert_eq!(sample_float(&g, 1.0), Some(7.0));
    }

    #[test]
    fn euler_xyz_engine_formula() {
        // Gamebryo SetFromEulerAngles exact outputs (see quat_from_euler_xyz)
        let q = quat_from_euler_xyz(0.0, 0.0, 0.0);
        assert!((q.w - 1.0).abs() < 1e-6 && q.x.abs() < 1e-6);
        let q = quat_from_euler_xyz(std::f32::consts::PI, 0.0, 0.0);
        assert!((q.y + 1.0).abs() < 1e-5 && q.w.abs() < 1e-5, "q={q:?}");
        let q = quat_from_euler_xyz(0.0, std::f32::consts::PI, 0.0);
        assert!((q.z - 1.0).abs() < 1e-5 && q.w.abs() < 1e-5, "q={q:?}");
        // arbitrary angles: result must be a valid rotation (unit length)
        let q = quat_from_euler_xyz(0.3, -0.7, 1.1);
        assert!((q.length() - 1.0).abs() < 1e-5);
    }

    #[test]
    fn bool_keys_step_semantics() {
        let g = KeyGroup {
            interpolation: KeyType::Const,
            keys: vec![
                Key { time: 0.0, value: true, forward: None, backward: None, tbc: None },
                Key { time: 1.0, value: false, forward: None, backward: None, tbc: None },
                Key { time: 2.0, value: true, forward: None, backward: None, tbc: None },
            ],
        };
        assert_eq!(sample_bool_keys(&g, -1.0), Some(true));
        assert_eq!(sample_bool_keys(&g, 0.5), Some(true));
        assert_eq!(sample_bool_keys(&g, 1.0), Some(false));
        assert_eq!(sample_bool_keys(&g, 1.5), Some(false));
        assert_eq!(sample_bool_keys(&g, 2.0), Some(true));
        assert_eq!(sample_bool_keys(&g, 99.0), Some(true));
    }

    #[test]
    fn blend_float_renormalizes() {
        // two constant sources 0.0 and 10.0 with weights 1 and 3 -> 7.5
        let src = |v: f32| NiFloatData {
            data: KeyGroup { interpolation: KeyType::Const, keys: vec![fkey(0.0, v)] },
        };
        let kf = empty_kf(vec![
            NifBlock::NiFloatData(src(0.0)),
            NifBlock::NiFloatData(src(10.0)),
            NifBlock::NiFloatInterpolator(NiFloatInterpolator { value: 0.0, data: 0 }),
            NifBlock::NiFloatInterpolator(NiFloatInterpolator { value: 0.0, data: 1 }),
            NifBlock::NiBlendFloatInterpolator(NiBlendFloatInterpolator {
                blend: NiBlendCore {
                    flags: 0,
                    weight_threshold: 0.0,
                    items: vec![
                        InterpBlendItem { interpolator: 2, weight: 1.0, normalized_weight: 0.25, priority: 0, ease_spinner: 0.0 },
                        InterpBlendItem { interpolator: 3, weight: 3.0, normalized_weight: 0.75, priority: 0, ease_spinner: 0.0 },
                    ],
                },
                value: 0.0,
            }),
        ]);
        let v = sample_float_interpolator(&kf, 4, 0.0).unwrap();
        assert!((v - 7.5).abs() < 1e-5, "v={v}");
    }

    #[test]
    fn morph_relative_target_zero_forced() {
        let morph = NiMorphData {
            num_vertices: 1,
            relative_targets: 1,
            morphs: vec![
                MorphTarget { frame_name_index: -1, vectors: vec![Vector3 { x: 1.0, y: 2.0, z: 3.0 }] },
                MorphTarget { frame_name_index: -1, vectors: vec![Vector3 { x: 0.5, y: 0.0, z: 0.0 }] },
            ],
        };
        let ctlr = NiGeomMorpherController {
            ctlr: NiTimeController {
                next_controller: -1,
                flags: 0,
                frequency: 1.0,
                phase: 0.0,
                start_time: 0.0,
                stop_time: 1.0,
                target: -1,
            },
            morpher_flags: 0,
            data: 0,
            always_update: 0,
            interpolator_weights: vec![
                MorphWeight { interpolator: -1, weight: 0.25 },
                MorphWeight { interpolator: -1, weight: 0.5 },
            ],
        };
        let kf = empty_kf(vec![
            NifBlock::NiMorphData(morph),
            NifBlock::NiGeomMorpherController(ctlr),
        ]);
        // target 0 weight forced to 1.0 despite stored 0.25
        let w = evaluate_morph_weights(&kf, 1, 0.0).unwrap();
        assert_eq!(w, vec![1.0, 0.5]);
        if let Some(NifBlock::NiMorphData(d)) = kf.blocks.get(0) {
            let verts = apply_morph_targets(d, &w, 1).unwrap();
            assert_eq!(verts, vec![[1.25, 2.0, 3.0]]);
        } else {
            panic!("morph data missing");
        }
    }

    #[test]
    fn tread_lerp_midpoint() {
        let data = NiFloatData {
            data: KeyGroup { interpolation: KeyType::Const, keys: vec![fkey(0.0, 0.5)] },
        };
        let tread = fo3_nif::BSTreadTransfInterpolator {
            tread_transforms: vec![fo3_nif::BSTreadTransform {
                name_index: 1,
                transform_1: NiQuatTransform {
                    translation: Vector3 { x: 0.0, y: 0.0, z: 0.0 },
                    rotation: Quaternion::default(),
                    scale: 1.0,
                },
                transform_2: NiQuatTransform {
                    translation: Vector3 { x: 10.0, y: 0.0, z: 0.0 },
                    rotation: Quaternion::default(),
                    scale: 3.0,
                },
            }],
            data: 0,
        };
        let kf = empty_kf(vec![
            NifBlock::NiFloatData(data),
            NifBlock::BSTreadTransfInterpolator(tread),
        ]);
        let out = sample_tread_transforms(&kf, 1, 0.0);
        assert_eq!(out.len(), 1);
        assert_eq!(out[0].0, 1);
        assert_eq!(out[0].1.translation, Some(Vec3::new(5.0, 0.0, 0.0)));
        assert_eq!(out[0].1.scale, Some(2.0));
    }

    #[test]
    fn controller_local_time_cycles() {
        let ctlr = NiTimeController {
            next_controller: -1,
            flags: 0, // cycle bits (>>1)&3 == 0 -> Loop
            frequency: 1.0,
            phase: 0.0,
            start_time: 0.0,
            stop_time: 2.0,
            target: -1,
        };
        assert!((controller_local_time(&ctlr, 2.5) - 0.5).abs() < 1e-6);
        let mut clamp = ctlr.clone();
        clamp.flags = 2 << 1;
        assert!((controller_local_time(&clamp, 9.0) - 2.0).abs() < 1e-6);
        let mut rev = ctlr.clone();
        rev.flags = 1 << 1;
        assert!((controller_local_time(&rev, 3.0) - 1.0).abs() < 1e-6);
    }
}
