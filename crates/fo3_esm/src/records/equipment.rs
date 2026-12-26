use std::io;

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::FormId;

/// 武器 (Weapon) レコード。
///
/// 参照: 実データ (Fallout3.esm, WEAP 301 件) と原典バイナリの実測に基づく。
/// - `DATA` は Fallout 3 では 15 バイト固定: Value(i32), Health(i32),
///   Weight(f32), Damage(i16), ClipSize(u8)。
///   旧実装は Oblivion 形式 (28 バイト前提) で読んでいたため、実データでは
///   全フィールドが 0 のままだった (Phase 7 で実測により判明・修正)。
/// - `DNAM` は 136 バイト (一部 120/124 バイトの変種あり)。
/// - `CRDT` は 16 バイト。`VNAM` はサウンドレベル。
#[derive(Clone, Debug, Default)]
pub struct WeapRecord {
    pub form_id: FormId,
    pub flags: u32,
    pub editor_id: Option<String>,
    pub full_name: Option<String>,
    pub model: Option<String>,
    pub icon: Option<String>,
    pub mini_icon: Option<String>,
    pub script_id: Option<FormId>,
    pub pickup_sound: Option<FormId>,
    pub drop_sound: Option<FormId>,
    pub ammo_id: Option<FormId>,
    /// 武器種別 (DNAM @0 のアニメーション種別と同一値)
    pub weapon_type: u32,
    /// アニメーション速度倍率 (DNAM @4)
    pub speed: f32,
    /// 射程 (DNAM @8)
    pub reach: f32,
    /// 武器フラグ (DNAM @12)
    pub weap_flags: u32,
    /// 価格 (DATA @0, i32)
    pub value: u32,
    /// 耐久 (DATA @4, i32)
    pub health: u32,
    /// 重量 (DATA @8, f32)
    pub weight: f32,
    /// 基礎ダメージ (DATA @12, i16)
    pub damage: u16,
    /// 装弾数 (DATA @14, u8)
    pub clip_size: u8,
    /// DNAM 本体 (存在する場合)
    pub dnam: Option<WeapDnam>,
    /// CRDT 本体 (存在する場合)
    pub crdt: Option<WeapCrdt>,
    /// サウンドレベル (VNAM)
    pub sound_level: Option<u32>,
    /// 発射体の上書き (NNAM)
    pub projectile_override: Option<FormId>,
    /// 発射音 3D (SNAM)
    pub attack_sound_3d: Option<FormId>,
    /// 発射音 2D (XNAM)
    pub attack_sound_2d: Option<FormId>,
    /// 遠距離発射音 (NAM7)
    pub attack_sound_dist: Option<FormId>,
    /// 空撃ち/不発音 (TNAM)
    pub attack_fail_sound: Option<FormId>,
    /// リロード音 (UNAM)
    pub reload_sound: Option<FormId>,
    /// 抜刀音 (NAM9)
    pub equip_sound: Option<FormId>,
    /// 納刀音 (NAM8)
    pub unequip_sound: Option<FormId>,
    /// 全サブレコードをロスレス保持
    pub unknown_subrecords: Vec<Subrecord>,
}

/// WEAP `DNAM` (136 バイト標準)。
///
/// オフセットは Fallout3.esm の全 301 件に対する実測で確定した。
/// 意味未確定のスロットは名前を付けず、オフセット名で保持する。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeapDnam {
    /// @0 アニメーション種別 (0: 素手, 1: 片手近接, 2: 両手近接, 3: 片手銃,
    /// 5/6: ライフル系, 8: 両手自動, 9: 火炎放射, 10: 手榴弾, 11: 地雷, 12: 瓶蓋地雷)
    pub animation_type: u32,
    /// @4 アニメーション速度倍率
    pub animation_multiplier: f32,
    /// @8 射程 (近接武器のリーチ、銃器では 0〜1.0)
    pub reach: f32,
    /// @12 フラグビット群
    pub flags: u32,
    /// @16 最小拡散 (度)。例: スナイパーライフル 0.0, アサルトライフル 1.5
    pub min_spread: f32,
    /// @20 最大拡散 (度)。例: スナイパーライフル 1.0, アサルトライフル 4.0
    pub max_spread: f32,
    /// @24 意味未確定 (銃器で 1.0 / 0.5 / 0.0 の分布)
    pub field_24: f32,
    /// @28 意味未確定
    pub field_28: u32,
    /// @32 意味未確定
    pub field_32: u32,
    /// @36 既定の発射体 (PROJ) の FormID。銃器では全件 PROJ を指すことを実測で確認
    pub projectile: FormId,
    /// @40 意味未確定 (FormID ではない値が入る)
    pub field_40: u32,
    /// @44 射程系ペアの下側 (意味の詳細は未確定。例: スナイパー 800, 拳銃 256)
    pub range_min: f32,
    /// @48 射程系ペアの上側 (例: スナイパー 5900, 拳銃 768)
    pub range_max: f32,
    /// @52..68 未確定領域 (生バイト保持)
    pub field_52_67: [u8; 16],
    /// @68 V.A.T.S. アクションポイント消費 (f32)。
    /// 実測: 10mm ピストル 17, アサルトライフル 23, スナイパーライフル 38,
    /// ミサイルランチャー 55, 火炎放射器 50。
    pub vats_ap_cost: f32,
    /// @72 以降の残余 (生バイト保持)
    pub tail: Vec<u8>,
}

impl WeapDnam {
    /// `weaponFlags1` (DNAM @12 下位 1 バイト、bit1 = オートマチック)。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:298` (`+0x100`)
    pub fn weapon_flags1(&self) -> u8 {
        (self.flags & 0xFF) as u8
    }

    /// 1 射撃あたりの発射体数 `numProjectiles` (DNAM @42 = `field_40` の第 2 バイト)。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:312` (`+0x11E`)
    pub fn num_projectiles(&self) -> u8 {
        ((self.field_40 >> 16) & 0xFF) as u8
    }

    /// 1 射撃あたりの弾薬消費数 `ammoUse` (DNAM @14 = `flags` の第 2 バイト)。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:300` (`+0x102`)
    pub fn ammo_use(&self) -> u8 {
        ((self.flags >> 16) & 0xFF) as u8
    }

    /// 構え時 FOV `sightFOV` (DNAM @28 = `field_28` を f32 復号)。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:305` (`+0x110`)
    pub fn sight_fov(&self) -> f32 {
        f32::from_bits(self.field_28)
    }

    /// 発射反動左モーター強度 `rumbleLeftMotor` (DNAM @72 = `tail[0..4]`)。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:320` (`+0x13C`)
    pub fn rumble_left_motor(&self) -> f32 {
        if self.tail.len() >= 4 {
            f32_at(&self.tail, 0)
        } else {
            0.0
        }
    }

    /// 発射反動右モーター強度 `rumbleRightMotor` (DNAM @76 = `tail[4..8]`)。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:321` (`+0x140`)
    pub fn rumble_right_motor(&self) -> f32 {
        if self.tail.len() >= 8 {
            f32_at(&self.tail, 4)
        } else {
            0.0
        }
    }

    /// 発射反動持続時間 `rumbleDuration` (DNAM @80 = `tail[8..12]`)。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:322` (`+0x144`)
    pub fn rumble_duration(&self) -> f32 {
        if self.tail.len() >= 12 {
            f32_at(&self.tail, 8)
        } else {
            0.0
        }
    }

    /// 武器フラグ2 `weaponFlags2` (DNAM @56 = `field_52_67[4..8]`)。
    /// bit7 (0x80) = `OverrideDamageToWeaponMult`, bit5 (0x20) = `NotUsedInNormalCombat`。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:317` (`+0x12C`)
    pub fn weapon_flags2(&self) -> u32 {
        u32::from_le_bytes([
            self.field_52_67[4],
            self.field_52_67[5],
            self.field_52_67[6],
            self.field_52_67[7],
        ])
    }

    /// 武器摩耗倍率 `damageToWeaponMult` (DNAM @84 = `tail[12..16]`)。
    /// `weaponFlags2 & 0x80` が立っているときに `FUN_00582640` が使用する。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:324` (`+0x148`)
    pub fn damage_to_weapon_mult(&self) -> f32 {
        if self.tail.len() >= 16 {
            f32_at(&self.tail, 12)
        } else {
            1.0
        }
    }
}

/// WEAP `CRDT` (16 バイト固定): クリティカル関連データ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeapCrdt {
    /// @0 クリティカルダメージ (u16)
    pub damage: u16,
    /// @2 上位ワード (実データではほぼ 0。32 ビット値の分割は未確定のため分離保持)
    pub damage_high: u16,
    /// @4 クリティカル確率の百分率倍率 (f32)。例: アサルト 1.0, スナイパー 5.0
    pub chance_percent_mult: f32,
    /// @8 死亡時クリティカル効果フラグ
    pub on_death_flag: u8,
    /// @9..12 予約 (生バイト保持)
    pub reserved_9_11: [u8; 3],
    /// @12 クリティカル効果 (SPEL 等) の FormID
    pub effect: FormId,
}

fn u32_at(d: &[u8], o: usize) -> u32 {
    u32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn i32_at(d: &[u8], o: usize) -> i32 {
    i32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn f32_at(d: &[u8], o: usize) -> f32 {
    f32::from_le_bytes([d[o], d[o + 1], d[o + 2], d[o + 3]])
}
fn form_at(d: &[u8], o: usize) -> FormId {
    FormId(u32_at(d, o))
}

impl WeapRecord {
    /// 修理対象アイテムリスト (`REPL`, `BGSRepairItemList`) の FormID を返す。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:289` (`+0x0BC`)
    pub fn repair_list(&self) -> Option<FormId> {
        self.unknown_subrecords
            .iter()
            .find(|s| &s.type_id.0 == b"REPL" && s.data.len() >= 4)
            .map(|s| form_at(&s.data, 0))
            .filter(|id| id.0 != 0)
    }

    /// レコードヘッダーとサブレコード列から WeapRecord をパースする。
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = WeapRecord {
            form_id: header.form_id,
            flags: header.flags,
            unknown_subrecords: subrecords.to_vec(),
            ..Default::default()
        };

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => {
                    rec.editor_id = Some(sub.as_string());
                }
                b"FULL" => {
                    rec.full_name = Some(sub.as_string());
                }
                b"MODL" => {
                    rec.model = Some(sub.as_string());
                }
                b"ICON" => {
                    rec.icon = Some(sub.as_string());
                }
                b"MICO" => {
                    rec.mini_icon = Some(sub.as_string());
                }
                b"SCRI" => {
                    if sub.data.len() >= 4 {
                        rec.script_id = Some(form_at(&sub.data, 0));
                    }
                }
                b"YNAM" => {
                    if sub.data.len() >= 4 {
                        rec.pickup_sound = Some(form_at(&sub.data, 0));
                    }
                }
                b"ZNAM" => {
                    if sub.data.len() >= 4 {
                        rec.drop_sound = Some(form_at(&sub.data, 0));
                    }
                }
                b"SNAM" => {
                    if sub.data.len() >= 4 {
                        rec.attack_sound_3d = Some(form_at(&sub.data, 0));
                    }
                }
                b"XNAM" => {
                    if sub.data.len() >= 4 {
                        rec.attack_sound_2d = Some(form_at(&sub.data, 0));
                    }
                }
                b"NAM7" => {
                    if sub.data.len() >= 4 {
                        rec.attack_sound_dist = Some(form_at(&sub.data, 0));
                    }
                }
                b"TNAM" => {
                    if sub.data.len() >= 4 {
                        rec.attack_fail_sound = Some(form_at(&sub.data, 0));
                    }
                }
                b"UNAM" => {
                    if sub.data.len() >= 4 {
                        rec.reload_sound = Some(form_at(&sub.data, 0));
                    }
                }
                b"NAM9" => {
                    if sub.data.len() >= 4 {
                        rec.equip_sound = Some(form_at(&sub.data, 0));
                    }
                }
                b"NAM8" => {
                    if sub.data.len() >= 4 {
                        rec.unequip_sound = Some(form_at(&sub.data, 0));
                    }
                }
                b"NAM0" | b"AMMO" => {
                    if sub.data.len() >= 4 {
                        rec.ammo_id = Some(form_at(&sub.data, 0));
                    }
                }
                b"NNAM" => {
                    if sub.data.len() >= 4 {
                        rec.projectile_override = Some(form_at(&sub.data, 0));
                    }
                }
                b"VNAM" => {
                    if sub.data.len() >= 4 {
                        rec.sound_level = Some(u32_at(&sub.data, 0));
                    }
                }
                b"DATA" => {
                    // Fallout 3 Weapon Data: 15 bytes
                    // Value(i32), Health(i32), Weight(f32), Damage(i16), ClipSize(u8)
                    if sub.data.len() >= 15 {
                        let d = &sub.data;
                        rec.value = i32_at(d, 0) as u32;
                        rec.health = i32_at(d, 4) as u32;
                        rec.weight = f32_at(d, 8);
                        rec.damage = u16::from_le_bytes([d[12], d[13]]);
                        rec.clip_size = d[14];
                    }
                }
                b"DNAM" => {
                    let d = &sub.data;
                    if d.len() >= 52 {
                        let mut dnam = WeapDnam {
                            animation_type: u32_at(d, 0),
                            animation_multiplier: f32_at(d, 4),
                            reach: f32_at(d, 8),
                            flags: u32_at(d, 12),
                            min_spread: f32_at(d, 16),
                            max_spread: f32_at(d, 20),
                            field_24: f32_at(d, 24),
                            field_28: u32_at(d, 28),
                            field_32: u32_at(d, 32),
                            projectile: form_at(d, 36),
                            field_40: u32_at(d, 40),
                            range_min: f32_at(d, 44),
                            range_max: f32_at(d, 48),
                            ..Default::default()
                        };
                        if d.len() >= 68 {
                            dnam.field_52_67.copy_from_slice(&d[52..68]);
                        }
                        if d.len() >= 72 {
                            dnam.vats_ap_cost = f32_at(d, 68);
                            dnam.tail = d[72..].to_vec();
                        }
                        rec.weapon_type = dnam.animation_type;
                        rec.speed = dnam.animation_multiplier;
                        rec.reach = dnam.reach;
                        rec.weap_flags = dnam.flags;
                        rec.dnam = Some(dnam);
                    }
                }
                b"CRDT" => {
                    let d = &sub.data;
                    if d.len() >= 16 {
                        rec.crdt = Some(WeapCrdt {
                            damage: u16::from_le_bytes([d[0], d[1]]),
                            damage_high: u16::from_le_bytes([d[2], d[3]]),
                            chance_percent_mult: f32_at(d, 4),
                            on_death_flag: d[8],
                            reserved_9_11: [d[9], d[10], d[11]],
                            effect: form_at(d, 12),
                        });
                    }
                }
                _ => {}
            }
        }

        Ok(rec)
    }
}

/// 弾薬 (Ammunition) レコード。
///
/// 参照: 実データ (Fallout3.esm, AMMO 33 件) の実測。
/// `DATA` は Fallout 3 では 13 バイト固定: Speed(f32), Flags(u32),
/// Value(i32), 末尾 1 バイト (意味未確定)。
/// Oblivion 形式の重量・ダメージフィールドは Fallout 3 の AMMO DATA には
/// 存在しない。`ONAM` は短縮名文字列。
#[derive(Clone, Debug, Default)]
pub struct AmmoRecord {
    pub form_id: FormId,
    pub flags: u32,
    pub editor_id: Option<String>,
    pub full_name: Option<String>,
    /// 短縮名 (ONAM)
    pub short_name: Option<String>,
    pub model: Option<String>,
    pub icon: Option<String>,
    /// 発射体速度倍率 (DATA @0, f32)。実測: 通常弾 1.0, エネルギー系 10.0
    pub speed: f32,
    /// 弾薬フラグ (DATA @4)
    pub ammo_flags: u32,
    /// 価格 (DATA @8, i32)
    pub value: u32,
    /// 重量。Fallout 3 の AMMO DATA には存在しないため常に 0
    pub weight: f32,
    /// ダメージ。Fallout 3 の AMMO DATA には存在しないため常に 0
    pub damage: u16,
    /// DATA @12 の末尾バイト (意味未確定: 実測分布 1/2/5/12/20/24/100)
    pub data_tail_byte: u8,
    /// 発射音 3D (SNAM)
    pub attack_sound_3d: Option<FormId>,
    /// 発射音 2D (XNAM)
    pub attack_sound_2d: Option<FormId>,
    /// 遠距離発射音 (NAM7)
    pub attack_sound_dist: Option<FormId>,
    /// 空撃ち/不発音 (TNAM)
    pub attack_fail_sound: Option<FormId>,
    /// リロード音 (UNAM)
    pub reload_sound: Option<FormId>,
    /// 抜刀音 (NAM9)
    pub equip_sound: Option<FormId>,
    /// 納刀音 (NAM8)
    pub unequip_sound: Option<FormId>,
    /// 全サブレコードをロスレス保持
    pub unknown_subrecords: Vec<Subrecord>,
}

impl AmmoRecord {
    /// レコードヘッダーとサブレコード列から AmmoRecord をパースする。
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        let mut rec = AmmoRecord {
            form_id: header.form_id,
            flags: header.flags,
            unknown_subrecords: subrecords.to_vec(),
            ..Default::default()
        };

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => {
                    rec.editor_id = Some(sub.as_string());
                }
                b"FULL" => {
                    rec.full_name = Some(sub.as_string());
                }
                b"ONAM" => {
                    rec.short_name = Some(sub.as_string());
                }
                b"MODL" => {
                    rec.model = Some(sub.as_string());
                }
                b"ICON" => {
                    rec.icon = Some(sub.as_string());
                }
                b"DATA" => {
                    // Fallout 3 Ammo Data: 13 bytes
                    // Speed(f32), Flags(u32), Value(i32), Tail(u8)
                    if sub.data.len() >= 13 {
                        let d = &sub.data;
                        rec.speed = f32_at(d, 0);
                        rec.ammo_flags = u32_at(d, 4);
                        rec.value = i32_at(d, 8) as u32;
                        rec.data_tail_byte = d[12];
                    }
                }
                _ => {}
            }
        }

        Ok(rec)
    }
}

// ---------- 正典ロードボディ (AMMO) ----------

use crate::records::load_body::{tag, LoadFile};

/// 弾薬レコードのロードボディが書き込む先。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct AmmoLoadState {
    /// エディタ ID (EDID)
    pub edid: String,
    /// 説明文 (ONAM)
    pub description: String,
    /// 拾い音 (YNAM) の値
    pub pickup_sound: u32,
    /// 置き音 (ZNAM) の値
    pub putdown_sound: u32,
    /// DATA ブロック (8 バイト読み)
    pub data_block: Vec<u8>,
    /// DATA 後にエンディアン変換が行われたか
    pub data_swapped: bool,
}

impl AmmoLoadState {
    /// 正典ロードボディ: 型チェック (41) → 共通ロード →
    /// フラグ設定 (false) → チャンクループ。Clear は正典ボディに無い。
    pub fn load_body(&mut self, file: &mut LoadFile) -> bool {
        if file.check_form_type() != 41 {
            return false;
        }
        file.common_load();
        file.set_load_flag(false);
        loop {
            let chunk = file.next_chunk();
            if chunk == 0 {
                break;
            }
            match chunk {
                c if c == tag(b"EDID") => {
                    let text = file.read_text(512);
                    file.call("set_editor_id");
                    self.edid = text;
                }
                c if c == tag(b"OBND") => file.call("bounds"),
                c if c == tag(b"FULL") => file.call("full_name"),
                c if c == tag(b"MODL") || c == tag(b"MODT") || c == tag(b"MODD") || c == tag(b"MOSD") => {
                    file.call("model");
                }
                c if c == tag(b"MODS") => {
                    let size = file.chunk_size;
                    let _buf = file.read_bytes(size);
                    file.call("model_texture_swap");
                }
                c if c == tag(b"ICON") => file.call("texture_load"),
                c if c == tag(b"MICO") => file.call("message_icon"),
                c if c == tag(b"DEST") || c == tag(b"DSTD") => file.call("destructible"),
                c if c == tag(b"YNAM") => {
                    let value = file.read_u32();
                    self.pickup_sound = value;
                }
                c if c == tag(b"ZNAM") => {
                    let value = file.read_u32();
                    self.putdown_sound = value;
                }
                c if c == tag(b"DATA") => {
                    self.data_block = file.read_block(8);
                }
                c if c == tag(b"ONAM") => {
                    let text = file.read_text(0);
                    file.call("set_description");
                    self.description = text;
                }
                _ => {}
            }
            if chunk == tag(b"DATA") && file.endian {
                file.call("data_endian_swap");
                self.data_swapped = true;
            }
            if !file.advance() {
                break;
            }
        }
        true
    }
}

#[cfg(test)]
mod ammo_load_body_tests {
    use super::*;

    #[test]
    fn ammo_load_body_trace() {
        let mut st = AmmoLoadState::default();
        let mut f = LoadFile::new(40, vec![tag(b"DATA")]);
        assert!(!st.load_body(&mut f));
        assert_eq!(f.log, ["type_check"]);
        let mut st = AmmoLoadState::default();
        let mut f = LoadFile::new(41, vec![tag(b"YNAM"), tag(b"ZNAM"), tag(b"DATA"), 0]);
        f.u32_value = 0x77;
        f.endian = true;
        assert!(st.load_body(&mut f));
        assert_eq!(st.pickup_sound, 0x77);
        assert_eq!(st.putdown_sound, 0x77);
        assert_eq!(st.data_block.len(), 8);
        assert!(st.data_swapped);
        assert_eq!(f.log[..3], ["type_check", "common_load", "set_load_flag(false)"]);
        assert!(!f.log.iter().any(|e| e == "clear"));
    }

    #[test]
    fn ammo_mods_chunk_fires_texture_swap() {
        // 正典のテクスチャスワップ case は MODS タグ (旧 SMOD では発火しない)
        let mut st = AmmoLoadState::default();
        let mut f = LoadFile::new(41, vec![tag(b"MODS"), 0]);
        assert!(st.load_body(&mut f));
        assert!(f.log.iter().any(|e| e == "model_texture_swap"));
    }
}
