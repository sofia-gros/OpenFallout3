//! Phase 10b 固定バイト列テスト: 実レコードから採取したバイト列で
//! 各パーサーのフィールド対応を固定する (実データ不要で常時実行)。

use fo3_esm::records::CellRecord;
use fo3_esm::types::{
    FormId, FourCC, REC_CELL, REC_CLMT, REC_GRAS, REC_LGTM, REC_REGN, REC_TREE, REC_WATR,
    REC_WTHR, SUB_ANAM, SUB_BNAM, SUB_CNAM, SUB_DATA, SUB_DNAM, SUB_EDID, SUB_FNAM, SUB_GNAM,
    SUB_ICON, SUB_LNAM, SUB_LTMP, SUB_MODL, SUB_ONAM, SUB_RDAT, SUB_RDSD,
    SUB_RCLR, SUB_RPLD, SUB_RPLI, SUB_SNAM, SUB_TNAM, SUB_WLST, SUB_WNAM, SUB_XCLL, SUB_XNAM,
};
use fo3_esm::{
    ClmtRecord, GrasRecord, LgtmRecord, RecordHeader, RegnRecord, Subrecord, TimeOfDay,
    TreeRecord, WatrRecord, WthrRecord, LNAM_INHERIT_AMBIENT,
};

fn header(type_id: FourCC, form_id: u32) -> RecordHeader {
    RecordHeader {
        type_id,
        data_size: 0,
        flags: 0,
        form_id: FormId(form_id),
        vc_info: 0,
        form_version: 15,
        vc_info2: 0,
    }
}

fn sub(type_id: FourCC, data: Vec<u8>) -> Subrecord {
    Subrecord { type_id, data }
}

fn f32s(values: &[f32]) -> Vec<u8> {
    values.iter().flat_map(|f| f.to_le_bytes()).collect()
}

#[test]
fn wthr_megaton_fallout_decay() {
    // MegatonFalloutDecay (0x0006A076) の実バイト列。
    let subs = vec![
        sub(SUB_EDID, b"MegatonFalloutDecay\0".to_vec()),
        sub(
            SUB_DATA,
            vec![50, 45, 45, 87, 64, 0, 0, 0, 0, 0, 255, 1, 0, 0, 0],
        ),
        sub(SUB_LNAM, 4u32.to_le_bytes().to_vec()),
        sub(SUB_ONAM, vec![22, 0, 0, 58]),
        sub(SUB_FNAM, f32s(&[500.0, 2250.0, 0.0, 1250.0, 0.4, 0.4])),
        sub(SUB_DNAM, b"Sky\\Alpha.dds\0".to_vec()),
        sub(SUB_CNAM, b"Sky\\WastelandCloudHorizon02.dds\0".to_vec()),
    ];
    let rec = WthrRecord::from_record(&header(REC_WTHR, 0x0006_A076), &subs).unwrap();
    assert_eq!(rec.edid, "MegatonFalloutDecay");
    assert_eq!(rec.params.wind_speed, 50);
    assert_eq!(rec.params.cloud_speed_lower, 45);
    assert_eq!(rec.params.trans_delta, 87);
    assert_eq!(rec.params.sun_glare, 64);
    assert_eq!(rec.params.thunder_frequency, 255);
    assert!(rec.is_pleasant());
    assert!(!rec.is_rainy());
    assert_eq!(rec.lnam_unknown, 4);
    assert!((rec.cloud_speed(0) - 22.0 / 2550.0).abs() < 1e-6);
    assert!((rec.cloud_speed(3) - 58.0 / 2550.0).abs() < 1e-6);
    assert_eq!(rec.fog.at(1.0), (500.0, 2250.0, 0.4));
    assert_eq!(rec.fog.at(0.0), (0.0, 1250.0, 0.4));
    assert_eq!(rec.cloud_textures[0], "Sky\\Alpha.dds");
    assert_eq!(rec.cloud_textures[1], "Sky\\WastelandCloudHorizon02.dds");
}

#[test]
fn clmt_urban_dc_mon_top() {
    // UrbanDCMONTopClimate (0x0003A1F6) の実バイト列。
    let mut wlst = Vec::new();
    wlst.extend_from_slice(&0x0003_A236u32.to_le_bytes());
    wlst.extend_from_slice(&100i32.to_le_bytes());
    wlst.extend_from_slice(&0u32.to_le_bytes());
    let subs = vec![
        sub(SUB_EDID, b"UrbanDCMONTopClimate\0".to_vec()),
        sub(SUB_WLST, wlst),
        sub(SUB_TNAM, vec![0x1E, 0x36, 0x60, 0x78, 0x00, 0x83]),
        sub(SUB_FNAM, b"Sky\\Sun.dds\0".to_vec()),
        sub(SUB_GNAM, b"Sky\\SunGlare.dds\0".to_vec()),
        sub(SUB_MODL, b"Sky\\Stars.nif\0".to_vec()),
    ];
    let rec = ClmtRecord::from_record(&header(REC_CLMT, 0x0003_A1F6), &subs).unwrap();
    assert_eq!(rec.weather_list.len(), 1);
    assert_eq!(rec.weather_list[0].weather, FormId(0x0003_A236));
    assert_eq!(rec.total_chance(), 100);
    assert_eq!(rec.pick_weather(0.0), Some(FormId(0x0003_A236)));
    assert_eq!(rec.pick_weather(0.999), Some(FormId(0x0003_A236)));
    assert_eq!(rec.sunrise_begin_hours(), 5.0);
    assert_eq!(rec.sunrise_end_hours(), 9.0);
    assert_eq!(rec.sunset_begin_hours(), 16.0);
    assert_eq!(rec.sunset_end_hours(), 20.0);
    assert_eq!(rec.phase_at(7.0), TimeOfDay::Sunrise);
    assert_eq!(rec.phase_at(12.0), TimeOfDay::Day);
    assert_eq!(rec.phase_at(18.0), TimeOfDay::Sunset);
    assert_eq!(rec.phase_at(23.0), TimeOfDay::Night);
    assert_eq!(rec.phase_at(3.0), TimeOfDay::Night);
    assert_eq!(rec.moon_phase_length, 0x83);
    assert_eq!(rec.sun_texture, "Sky\\Sun.dds");
    assert_eq!(rec.model, "Sky\\Stars.nif");
}

#[test]
fn watr_potomac_nr_shallow() {
    // PotomacNRShallow (0x0007E421) の実 DNAM をスロット値から再構成。
    let mut dnam = Vec::new();
    let floats: [f32; 49] = [
        3.0, 90.0, 0.2, 0.25, 275.0, 0.6, 0.75, 0.0, -1000.0, 580.0, 0.0, 0.0, 0.0, 0.0, 0.1,
        0.6, 0.985, 2.0, 0.01, 0.4, 0.6, 0.985, 10.0, 0.05, 17.03, 180.0, 10.0, 67.0, 0.065,
        0.033, 0.029, 0.0, 0.0797, 1.0, 1000.0, 1.0, -1000.0, 700.0, 600.0, 500.0, 0.0,
        10000.0, 100.0, 0.0, 0.0, 0.0, 0.3, 0.5254, 0.1377,
    ];
    dnam.extend_from_slice(&f32s(&floats));
    // 色スロット (10..12) と未使用スロット (13) はバイトで上書きする。
    dnam[40..44].copy_from_slice(&[0x5F, 0x65, 0x30, 0x00]);
    dnam[44..48].copy_from_slice(&[0x11, 0x11, 0x04, 0x00]);
    dnam[48..52].copy_from_slice(&[0x35, 0x31, 0x00, 0x00]);
    dnam[52..56].copy_from_slice(&[0x00, 0x1D, 0x47, 0x00]);
    let subs = vec![
        sub(SUB_EDID, b"PotomacNRShallow\0".to_vec()),
        sub(SUB_ANAM, vec![50]),
        sub(SUB_FNAM, vec![0x02]),
        sub(fo3_esm::types::SUB_MNAM, vec![0]),
        sub(SUB_SNAM, 0x000A_CE93u32.to_le_bytes().to_vec()),
        sub(SUB_XNAM, 0x0004_5656u32.to_le_bytes().to_vec()),
        sub(SUB_DATA, vec![0, 0]),
        sub(SUB_DNAM, dnam),
        sub(SUB_GNAM, vec![0; 12]),
    ];
    let rec = WatrRecord::from_record(&header(REC_WATR, 0x0007_E421), &subs).unwrap();
    assert_eq!(rec.opacity, 50);
    assert!(rec.is_reflective());
    assert!(!rec.causes_damage());
    assert_eq!(rec.sound, Some(FormId(0x000A_CE93)));
    assert_eq!(rec.actor_effect, Some(FormId(0x0004_5656)));
    assert_eq!(rec.damage, 0);
    let v = rec.visuals.unwrap();
    assert_eq!(v.legacy_head, [3.0, 90.0, 0.2, 0.25]);
    assert_eq!(v.sun_power, 275.0);
    assert_eq!(v.reflectivity_amount, 0.6);
    assert_eq!(v.fresnel_amount, 0.75);
    assert_eq!(v.above_water_fog_near, -1000.0);
    assert_eq!(v.above_water_fog_far, 580.0);
    assert_eq!(v.shallow_color, [0x5F, 0x65, 0x30, 0x00]);
    assert_eq!(v.deep_color, [0x11, 0x11, 0x04, 0x00]);
    assert_eq!(v.reflection_color, [0x35, 0x31, 0x00, 0x00]);
    assert_eq!(v.unused_after_colors, [0x00, 0x1D, 0x47, 0x00]);
    assert_eq!(v.rain_force, 0.1);
    assert_eq!(v.noise_wind_directions, [180.0, 10.0, 67.0]);
    assert_eq!(v.light_radius, 10000.0);
    assert_eq!(v.light_brightness, 100.0);
    assert!((v.noise_amplitude_scales[1] - 0.5254).abs() < 0.001);
}

#[test]
fn watr_long_data_variant() {
    // PPurityWater01Murky (0x000AED89) の実 DATA (186 バイト版) の
    // スロット値から再構成。46 スロット + 末尾 damage。
    let mut slots = [0f32; 46];
    slots[0] = 0.1;
    slots[1] = 90.0;
    slots[2] = 0.5;
    slots[3] = 1.0;
    slots[5] = 0.02;
    slots[6] = 0.03;
    slots[9] = 109.0;
    slots[14] = 0.1;
    slots[24] = 7.25;
    slots[41] = 3406.0;
    let mut data = f32s(&slots);
    data.extend_from_slice(&0u16.to_le_bytes());
    assert_eq!(data.len(), 186);
    let subs = vec![
        sub(SUB_EDID, b"PPurityWater01Murky\0".to_vec()),
        sub(SUB_DATA, data),
    ];
    let rec = WatrRecord::from_record(&header(REC_WATR, 0x000A_ED89), &subs).unwrap();
    let v = rec.visuals.unwrap();
    assert_eq!(v.legacy_head, [0.1, 90.0, 0.5, 1.0]);
    assert_eq!(v.sun_power, 0.0);
    assert_eq!(v.reflectivity_amount, 0.02);
    assert_eq!(v.fresnel_amount, 0.03);
    assert_eq!(v.above_water_fog_far, 109.0);
    assert_eq!(v.noise_scale, 7.25);
    assert_eq!(v.light_radius, 3406.0);
    assert_eq!(v.noise_amplitude_scales, [0.0; 3], "legacy layout has no amplitude scales");
    assert_eq!(rec.damage, 0);
}

#[test]
fn regn_audio_ext_dc_world_12() {
    // AudioExtDCWorld12 (0x0007EA0F) の実バイト列 (RPLD は先頭 4 点、
    // RDSD は先頭 1 要素に切り詰め)。
    let mut rpld = Vec::new();
    for pair in [
        [0x47B03CB2u32, 0xC6C3C4C2],
        [0x47C5916C, 0xC6C6FD06],
        [0x47C65F7C, 0xC70214FE],
        [0x47EDD0AE, 0xC70214FE],
    ] {
        rpld.extend_from_slice(&pair[0].to_le_bytes());
        rpld.extend_from_slice(&pair[1].to_le_bytes());
    }
    let mut rdsd = Vec::new();
    rdsd.extend_from_slice(&0x0002_69C5u32.to_le_bytes());
    rdsd.extend_from_slice(&15u32.to_le_bytes());
    rdsd.extend_from_slice(&599_808u32.to_le_bytes());
    let subs = vec![
        sub(SUB_EDID, b"AudioExtDCWorld12\0".to_vec()),
        sub(SUB_RCLR, vec![0x69, 0x69, 0x69, 0x00]),
        sub(SUB_WNAM, 0x0001_A264u32.to_le_bytes().to_vec()),
        sub(SUB_RPLI, 1024u32.to_le_bytes().to_vec()),
        sub(SUB_RPLD, rpld),
        sub(SUB_RDAT, vec![7, 0, 0, 0, 0, 50, 0, 0]),
        sub(SUB_RDSD, rdsd),
    ];
    let rec = RegnRecord::from_record(&header(REC_REGN, 0x0007_EA0F), &subs).unwrap();
    assert_eq!(rec.map_color, [0x69, 0x69, 0x69, 0x00]);
    assert_eq!(rec.worldspace, Some(FormId(0x0001_A264)));
    assert_eq!(rec.areas.len(), 1);
    assert_eq!(rec.areas[0].edge_falloff, 1024);
    assert_eq!(rec.areas[0].points.len(), 4);
    assert_eq!(rec.data_entries.len(), 1);
    let e = &rec.data_entries[0];
    assert_eq!(e.data_type, 7);
    assert!(!e.override_flag);
    assert_eq!(e.priority, 50);
    assert_eq!(e.sounds.len(), 1);
    assert_eq!(e.sounds[0].sound, FormId(0x0002_69C5));
    assert_eq!(e.sounds[0].flags, 15);
    assert!((e.sounds[0].chance_fraction() - 0.0599808).abs() < 1e-6);
}

#[test]
fn region_polygon_membership() {
    let area = fo3_esm::RegionArea {
        edge_falloff: 0,
        points: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 10.0], [0.0, 10.0]],
    };
    assert!(area.contains(5.0, 5.0));
    assert!(!area.contains(15.0, 5.0));
    assert!(!area.contains(-1.0, 5.0));
    assert!(!area.contains(5.0, -1.0));
}

#[test]
fn gras_wasteland_07() {
    // GrassWasteland07 (0x00063A8B) の実 DATA バイト列。
    let data: [u8; 32] = [
        0x1E, 0x00, 0x32, 0xCD, 0x00, 0x00, 0xCD, 0xCD, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
        0xB0, 0x41, 0x9A, 0x99, 0x99, 0x3E, 0x00, 0x00, 0x80, 0x3E, 0x00, 0x00, 0xD8, 0x41,
        0x06, 0xCD, 0xCD, 0xCD,
    ];
    let subs = vec![
        sub(SUB_EDID, b"GrassWasteland07\0".to_vec()),
        sub(SUB_DATA, data.to_vec()),
    ];
    let rec = GrasRecord::from_record(&header(REC_GRAS, 0x0006_3A8B), &subs).unwrap();
    assert_eq!(rec.density, 30);
    assert_eq!(rec.min_slope, 0);
    assert_eq!(rec.max_slope, 50);
    assert_eq!(rec.water_amount, 0);
    assert_eq!(rec.water_type, 0);
    assert_eq!(rec.position_range, 22.0);
    assert!((rec.height_range - 0.3).abs() < 1e-6);
    assert_eq!(rec.color_range, 0.25);
    assert_eq!(rec.wave_period, 27.0);
    assert_eq!(rec.flags, 0x06);
}

#[test]
fn tree_oasis_elm_01() {
    // OasisElm01 (0x0002662E) の実バイト列。
    let cnam: [u8; 32] = [
        0x00, 0x00, 0x20, 0x40, 0x00, 0x00, 0xA0, 0x40, 0x00, 0x00, 0xAA, 0x42, 0xCD, 0xCC,
        0x4C, 0x3E, 0xCD, 0xCC, 0x4C, 0x3E, 0x00, 0x02, 0x00, 0x00, 0x00, 0x00, 0x80, 0x3F,
        0x00, 0x00, 0x80, 0x3F,
    ];
    let subs = vec![
        sub(SUB_EDID, b"OasisElm01\0".to_vec()),
        sub(SUB_MODL, b"\\OasisElm01.spt\0".to_vec()),
        sub(SUB_ICON, b"ElmLeaves01.dds\0".to_vec()),
        sub(SUB_SNAM, 0x0004_9961u32.to_le_bytes().to_vec()),
        sub(SUB_CNAM, cnam.to_vec()),
        sub(SUB_BNAM, f32s(&[1525.7, 821.3])),
    ];
    let rec = TreeRecord::from_record(&header(REC_TREE, 0x0002_662E), &subs).unwrap();
    assert_eq!(rec.model, "\\OasisElm01.spt");
    assert_eq!(rec.icon, "ElmLeaves01.dds");
    assert_eq!(rec.seeds, vec![0x0004_9961]);
    assert_eq!(rec.leaf_curvature, 2.5);
    assert_eq!(rec.min_leaf_angle, 5.0);
    assert_eq!(rec.max_leaf_angle, 85.0);
    assert!((rec.branch_dimming - 0.2).abs() < 1e-6);
    assert_eq!(rec.shadow_radius, 512);
    assert_eq!(rec.rock_speed, 1.0);
    assert_eq!(rec.rustle_speed, 1.0);
    assert!((rec.billboard_width - 1525.7).abs() < 0.1);
    assert!((rec.billboard_height - 821.3).abs() < 0.1);
}

#[test]
fn lgtm_and_effective_lighting() {
    // NukaColaPlant02Template (0x0007E3B7) の実 DATA バイト列。
    let data: [u8; 40] = [
        0x0A, 0x23, 0x2F, 0x00, 0x17, 0x1E, 0x15, 0x00, 0x0F, 0x23, 0x2F, 0x00, 0x00, 0x00,
        0x80, 0x3F, 0x00, 0xE0, 0xAB, 0x45, 0x40, 0x01, 0x00, 0x00, 0xDC, 0x00, 0x00, 0x00,
        0x00, 0x00, 0x80, 0x3F, 0x00, 0x00, 0xAF, 0x45, 0xB8, 0x1E, 0x45, 0x3F,
    ];
    let subs = vec![
        sub(SUB_EDID, b"NukaColaPlant02Template\0".to_vec()),
        sub(SUB_DATA, data.to_vec()),
    ];
    let lgtm = LgtmRecord::from_record(&header(REC_LGTM, 0x0007_E3B7), &subs).unwrap();
    assert_eq!(lgtm.lighting.ambient, [0x0A, 0x23, 0x2F, 0x00]);
    assert_eq!(lgtm.lighting.fog_near, 1.0);
    assert_eq!(lgtm.lighting.fog_far, 5500.0);
    assert_eq!(lgtm.lighting.rotation_xy, 320);
    assert_eq!(lgtm.lighting.rotation_z, 220);
    assert_eq!(lgtm.lighting.fog_clip_dist, 5600.0);

    // セル側: 自前 XCLL + LTMP + LNAM (ambient のみ継承)。
    let mut xcll = vec![0u8; 40];
    xcll[0..4].copy_from_slice(&[1, 2, 3, 4]);
    xcll[12..16].copy_from_slice(&999.0f32.to_le_bytes());
    let cell_subs = vec![
        sub(SUB_XCLL, xcll),
        sub(SUB_LTMP, 0x0007_E3B7u32.to_le_bytes().to_vec()),
        sub(fo3_esm::types::SUB_LNAM, LNAM_INHERIT_AMBIENT.to_le_bytes().to_vec()),
    ];
    let cell = CellRecord::from_record(&header(REC_CELL, 0x10), &cell_subs).unwrap();
    let eff = cell.effective_lighting(Some(&lgtm)).unwrap();
    assert_eq!(eff.ambient, [0x0A, 0x23, 0x2F, 0x00], "ambient inherited from template");
    assert_eq!(eff.fog_near, 999.0, "fog near stays the cell's own");
    // LNAM が無ければ全てテンプレートから継承する。
    let cell_subs2 = vec![
        sub(SUB_XCLL, {
            let mut v = vec![0u8; 40];
            v[12..16].copy_from_slice(&999.0f32.to_le_bytes());
            v
        }),
        sub(SUB_LTMP, 0x0007_E3B7u32.to_le_bytes().to_vec()),
    ];
    let cell2 = CellRecord::from_record(&header(REC_CELL, 0x11), &cell_subs2).unwrap();
    let eff2 = cell2.effective_lighting(Some(&lgtm)).unwrap();
    assert_eq!(eff2.fog_near, 1.0, "no LNAM = inherit everything");
    // テンプレート未解決なら自前 XCLL がそのまま返る。
    let eff3 = cell.effective_lighting(None).unwrap();
    assert_eq!(eff3.fog_near, 999.0);
}
