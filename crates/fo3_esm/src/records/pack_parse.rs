//! PACK レコードのパース実装 (`PackRecord::parse`)。

use crate::records::pack::{PackIdleCollection, PackRecord, PackType};
use crate::records::pack_data::{
    assemble_section, PackDialogueData, PackEscortData, PackFollowData, PackLocation,
    PackPatrolData, PackSections, PackTarget, PackUseWeaponData,
};
use crate::records::pack_schedule::PackSchedule;
use crate::records::TargetCondition;
use crate::subrecord::Subrecord;
use crate::types::{
    FormId, SUB_CNAM, SUB_EDID, SUB_IDLA, SUB_IDLC, SUB_IDLF, SUB_IDLT, SUB_PKDT, SUB_PLDT,
    SUB_PSDT, SUB_PTDT,
};
use byteorder::{ByteOrder, LittleEndian};
use std::io;

impl PackRecord {
    /// サブレコード群から PACK レコードを解析・構築する。
    /// 参照元: `actor_support.rs:parse_package`
    pub fn parse(form_id: FormId, record_flags: u32, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut editor_id = None;
        let mut pack_type = PackType::Wander;
        let mut flags = 0u32;
        let mut behavior_flags = 0u16;
        let mut pkdt_byte5 = 0u8;
        let mut pkdt_tail = 0u32;
        let mut location = None;
        let mut locations2: Vec<PackLocation> = Vec::new();
        let mut target = None;
        let mut target2 = None;
        let mut schedule = None;
        let mut idle_flags = 0u8;
        let mut idle_count = 0u32;
        let mut idle_timer = 0.0f32;
        let mut idle_form_ids: Vec<FormId> = Vec::new();
        let mut idle_idlb = None;
        let mut quest_form_id = None;
        let mut combat_style_form_id = None;
        let mut conditions: Vec<TargetCondition> = Vec::new();
        let mut dialogue = None;
        let mut patrol = None;
        let mut follow = None;
        let mut escort = None;
        let mut use_weapon = None;
        let mut eat = false;
        let mut ambush = false;
        let mut use_item_at = false;
        // 手続きセクション: 0=開始前, 1=Begin, 2=End, 3=Change
        let mut section_state = 0u8;
        let mut saw_poba = false;
        let mut begin_subs: Vec<&Subrecord> = Vec::new();
        let mut end_subs: Vec<&Subrecord> = Vec::new();
        let mut change_subs: Vec<&Subrecord> = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"POBA" => {
                    saw_poba = true;
                    section_state = 1;
                }
                b"POEA" => {
                    section_state = 2;
                }
                b"POCA" => {
                    section_state = 3;
                }
                b"INAM" | b"SCHR" | b"SLSD" | b"SCVR" | b"SCRV" | b"SCRO" | b"SCTX" | b"SCDA" => {
                    match section_state {
                        2 => end_subs.push(sub),
                        3 => change_subs.push(sub),
                        _ => begin_subs.push(sub),
                    }
                }
                b"TNAM" => {
                    // TNAM はセクション所属。開始前出現時は Begin として扱う
                    match section_state {
                        2 => end_subs.push(sub),
                        3 => change_subs.push(sub),
                        _ => begin_subs.push(sub),
                    }
                }
                _ => match sub.type_id {
                    SUB_EDID => {
                        editor_id = Some(sub.as_string());
                    }
                    SUB_PKDT => {
                        let data = &sub.data;
                        if data.len() >= 4 {
                            flags = LittleEndian::read_u32(&data[0..4]);
                        }
                        if data.len() >= 5 {
                            pack_type = PackType::from(data[4]);
                        }
                        if data.len() >= 6 {
                            pkdt_byte5 = data[5];
                        }
                        if data.len() >= 8 {
                            behavior_flags = LittleEndian::read_u16(&data[6..8]);
                        }
                        if data.len() >= 12 {
                            pkdt_tail = LittleEndian::read_u32(&data[8..12]);
                        }
                    }
                    SUB_PLDT => {
                        location = PackLocation::parse(&sub.data);
                    }
                    SUB_PSDT => {
                        let data = &sub.data;
                        if data.len() >= 8 {
                            schedule = Some(PackSchedule {
                                month: data[0],
                                day_of_week: data[1],
                                date: data[2],
                                time: data[3],
                                duration: LittleEndian::read_u32(&data[4..8]),
                            });
                        }
                    }
                    SUB_PTDT => {
                        target = PackTarget::parse(&sub.data);
                    }
                    SUB_CNAM => {
                        if sub.data.len() >= 4 {
                            combat_style_form_id =
                                Some(FormId(LittleEndian::read_u32(&sub.data[0..4])));
                        }
                    }
                    SUB_IDLF => {
                        if let Some(&b0) = sub.data.first() {
                            idle_flags = b0;
                        }
                    }
                    SUB_IDLC => {
                        // 1 バイト形式と 4 バイト形式が混在する
                        if sub.data.len() >= 4 {
                            idle_count = LittleEndian::read_u32(&sub.data[0..4]);
                        } else if let Some(&b0) = sub.data.first() {
                            idle_count = b0 as u32;
                        }
                    }
                    SUB_IDLT => {
                        if sub.data.len() >= 4 {
                            idle_timer = LittleEndian::read_f32(&sub.data[0..4]);
                        }
                    }
                    SUB_IDLA => {
                        let complete_len = sub.data.len() / 4 * 4;
                        for chunk in sub.data[..complete_len].chunks_exact(4) {
                            let raw = LittleEndian::read_u32(chunk);
                            if raw != 0 {
                                idle_form_ids.push(FormId(raw));
                            }
                        }
                    }
                    _ => match &sub.type_id.0 {
                        b"PLD2" => {
                            if let Some(loc) = PackLocation::parse(&sub.data) {
                                locations2.push(loc);
                            }
                        }
                        b"PTD2" => {
                            target2 = PackTarget::parse(&sub.data);
                        }
                        b"QSTI" => {
                            if sub.data.len() >= 4 {
                                quest_form_id =
                                    Some(FormId(LittleEndian::read_u32(&sub.data[0..4])));
                            }
                        }
                        b"IDLB" => {
                            if sub.data.len() >= 4 {
                                idle_idlb =
                                    Some(LittleEndian::read_u32(&sub.data[0..4]));
                            }
                        }
                        b"PKDD" => {
                            dialogue = Some(PackDialogueData::parse(&sub.data));
                        }
                        b"PKPT" => {
                            patrol = Some(PackPatrolData::parse(&sub.data));
                        }
                        b"PKED" => {
                            eat = true;
                        }
                        b"PKFD" => {
                            if sub.data.len() >= 4 {
                                follow = Some(PackFollowData {
                                    value: LittleEndian::read_u32(&sub.data[0..4]),
                                });
                            }
                        }
                        b"PKE2" => {
                            if sub.data.len() >= 4 {
                                escort = Some(PackEscortData {
                                    value: LittleEndian::read_u32(&sub.data[0..4]),
                                });
                            }
                        }
                        b"PKW3" => {
                            use_weapon = Some(PackUseWeaponData::parse(&sub.data));
                        }
                        b"PKAM" => {
                            ambush = true;
                        }
                        b"PUID" => {
                            use_item_at = true;
                        }
                        b"CTDA" => {
                            if let Some(cond) = TargetCondition::parse(&sub.data) {
                                conditions.push(cond);
                            }
                        }
                        _ => {}
                    },
                },
            }
        }

        let idle_collection = if idle_form_ids.is_empty() && idle_idlb.is_none() {
            None
        } else {
            Some(PackIdleCollection {
                flags: idle_flags,
                count: idle_count,
                timer_seconds: idle_timer,
                animation_form_ids: idle_form_ids,
                idlb: idle_idlb,
            })
        };

        let sections = if saw_poba || !begin_subs.is_empty() || !end_subs.is_empty() || !change_subs.is_empty() {
            Some(PackSections {
                begin: assemble_section(&begin_subs),
                end: assemble_section(&end_subs),
                change: assemble_section(&change_subs),
            })
        } else {
            None
        };
        let topic_id = sections.as_ref().and_then(|s| s.begin.topic);

        Ok(Self {
            form_id,
            record_flags,
            editor_id,
            pack_type,
            flags,
            behavior_flags,
            pkdt_byte5,
            pkdt_tail,
            location,
            locations2,
            target,
            target2,
            schedule,
            idle_collection,
            quest_form_id,
            combat_style_form_id,
            topic_id,
            conditions,
            dialogue,
            patrol,
            follow,
            escort,
            use_weapon,
            eat,
            ambush,
            use_item_at,
            sections,
        })
    }
}

