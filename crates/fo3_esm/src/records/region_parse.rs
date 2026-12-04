//! # REGN パース実装 (Phase 10b)
//!
//! [`RegnRecord`] の `from_record` とその補助関数。
//! レイアウト根拠は `region` モジュールの冒頭を参照。

use super::region::{
    RegionArea, RegionDataEntry, RegionGrass, RegionObject, RegionSound, RegionWeather,
    RegnRecord, REGION_DATA_LAND,
};
use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, SUB_EDID, SUB_ICON, SUB_MICO, SUB_RDAT, SUB_RDGS, SUB_RDMD, SUB_RDMO, SUB_RDOT,
    SUB_RDMP, SUB_RDSD, SUB_RDWT, SUB_RCLR, SUB_RPLD, SUB_RPLI, SUB_WNAM,
};
use byteorder::{LittleEndian, ReadBytesExt};
use std::io::{self, Cursor, Read};

impl RegnRecord {
    /// サブレコード列から RegnRecord を生成する。
    pub fn from_record(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut edid = String::new();
        let mut icon = None;
        let mut mico = None;
        let mut map_color = [0u8; 4];
        let mut worldspace = None;
        let mut areas: Vec<RegionArea> = Vec::new();
        let mut data_entries: Vec<RegionDataEntry> = Vec::new();

        for sub in subrecords {
            match sub.type_id {
                SUB_EDID => edid = sub.as_string(),
                SUB_ICON => {
                    // RDAT の後 (種別 5 のペイロード) か、レコードレベルか。
                    if let Some(cur) = data_entries.last_mut() {
                        if cur.data_type == REGION_DATA_LAND {
                            cur.land_icon = Some(sub.as_string());
                            continue;
                        }
                    }
                    icon = Some(sub.as_string());
                }
                SUB_MICO => mico = Some(sub.as_string()),
                SUB_RCLR => {
                    if sub.data.len() < 4 {
                        return Err(invalid("REGN RCLR too small"));
                    }
                    map_color.copy_from_slice(&sub.data[..4]);
                }
                SUB_WNAM => worldspace = Some(sub.as_form_id()?),
                SUB_RPLI => {
                    areas.push(RegionArea {
                        edge_falloff: sub.as_u32()?,
                        points: Vec::new(),
                    });
                }
                SUB_RPLD => {
                    if sub.data.len() % 8 != 0 {
                        return Err(invalid("REGN RPLD must be a multiple of 8"));
                    }
                    let mut c = Cursor::new(&sub.data);
                    let mut points = Vec::with_capacity(sub.data.len() / 8);
                    for _ in 0..sub.data.len() / 8 {
                        points.push([
                            c.read_f32::<LittleEndian>()?,
                            c.read_f32::<LittleEndian>()?,
                        ]);
                    }
                    match areas.last_mut() {
                        Some(area) => area.points = points,
                        None => areas.push(RegionArea {
                            edge_falloff: 0,
                            points,
                        }),
                    }
                }
                SUB_RDAT => {
                    if sub.data.len() < 8 {
                        return Err(invalid("REGN RDAT too small"));
                    }
                    let mut c = Cursor::new(&sub.data);
                    let data_type = c.read_u32::<LittleEndian>()?;
                    let override_flag = c.read_u8()? != 0;
                    let priority = c.read_u8()?;
                    data_entries.push(RegionDataEntry {
                        data_type,
                        override_flag,
                        priority,
                        ..Default::default()
                    });
                }
                SUB_RDOT => {
                    let entry = current_entry(&mut data_entries)?;
                    if sub.data.len() % 52 != 0 {
                        return Err(invalid("REGN RDOT must be a multiple of 52"));
                    }
                    for chunk in sub.data.chunks_exact(52) {
                        entry.objects.push(parse_region_object(chunk));
                    }
                }
                SUB_RDMP => {
                    current_entry(&mut data_entries)?.map_name = Some(sub.as_string());
                }
                SUB_RDGS => {
                    let entry = current_entry(&mut data_entries)?;
                    if sub.data.len() % 8 != 0 {
                        return Err(invalid("REGN RDGS must be a multiple of 8"));
                    }
                    let mut c = Cursor::new(&sub.data);
                    for _ in 0..sub.data.len() / 8 {
                        let grass = FormId(c.read_u32::<LittleEndian>()?);
                        let mut unknown = [0u8; 4];
                        c.read_exact(&mut unknown)?;
                        entry.grasses.push(RegionGrass { grass, unknown });
                    }
                }
                SUB_RDMD => {
                    current_entry(&mut data_entries)?.music_type = Some(sub.as_u32()?);
                }
                SUB_RDMO => {
                    current_entry(&mut data_entries)?.music = Some(sub.as_form_id()?);
                }
                SUB_RDSD => {
                    let entry = current_entry(&mut data_entries)?;
                    for (sound, flags, chance) in read_triples(&sub.data)? {
                        entry.sounds.push(RegionSound {
                            sound: FormId(sound),
                            flags,
                            chance,
                        });
                    }
                }
                SUB_RDWT => {
                    let entry = current_entry(&mut data_entries)?;
                    for (weather, chance, global) in read_triples(&sub.data)? {
                        entry.weathers.push(RegionWeather {
                            weather: FormId(weather),
                            chance,
                            global: FormId(global),
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            icon,
            mico,
            map_color,
            worldspace,
            areas,
            data_entries,
        })
    }
}

fn current_entry(entries: &mut Vec<RegionDataEntry>) -> io::Result<&mut RegionDataEntry> {
    entries
        .last_mut()
        .ok_or_else(|| invalid("REGN payload subrecord before any RDAT"))
}

fn invalid(msg: &'static str) -> io::Error {
    io::Error::new(io::ErrorKind::InvalidData, msg)
}

/// 12 バイト要素 {u32, u32, u32} の列を読む (RDSD / RDWT 共通)。
fn read_triples(data: &[u8]) -> io::Result<Vec<(u32, u32, u32)>> {
    if data.len() % 12 != 0 {
        return Err(invalid("REGN entry list must be a multiple of 12"));
    }
    let mut c = Cursor::new(data);
    let mut out = Vec::with_capacity(data.len() / 12);
    for _ in 0..data.len() / 12 {
        out.push((
            c.read_u32::<LittleEndian>()?,
            c.read_u32::<LittleEndian>()?,
            c.read_u32::<LittleEndian>()?,
        ));
    }
    Ok(out)
}

/// RDOT 要素 (52 バイト) をオフセット指定でパースする。
fn parse_region_object(d: &[u8]) -> RegionObject {
    let u16le = |o: usize| u16::from_le_bytes([d[o], d[o + 1]]);
    let f32le = |o: usize| f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]]);
    RegionObject {
        object: FormId(u32::from_le_bytes([d[0], d[1], d[2], d[3]])),
        parent_index: u16le(4),
        unused_6: [d[6], d[7]],
        density: f32le(8),
        clustering: d[12],
        min_slope: d[13],
        max_slope: d[14],
        flags: d[15],
        radius_with_respect_to_parent: u16le(16),
        radius: u16le(18),
        unknown_20: [d[20], d[21], d[22], d[23]],
        max_height: f32le(24),
        sink: f32le(28),
        sink_variance: f32le(32),
        size_variance: f32le(36),
        angle_variance: [u16le(40), u16le(42), u16le(44)],
        unknown_46: [d[46], d[47], d[48], d[49], d[50], d[51]],
    }
}
