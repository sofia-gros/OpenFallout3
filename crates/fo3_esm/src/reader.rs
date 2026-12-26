//! # ESM / ESP リーダー
//!
//! ESM ファイルの逐次走査、グループトラバース、zlib 圧縮レコードの展開を担当。
//! 参照元: `references/openmw/components/esm4/reader.cpp`

use byteorder::{LittleEndian, ReadBytesExt};
use flate2::read::ZlibDecoder;
use std::collections::HashMap;
use std::fs::File;
use std::io::{self, BufReader, Cursor, Read, Seek, SeekFrom};
use std::path::Path;

use crate::header::{GroupHeader, RecordHeader};
use crate::records::{
    misc_items::AlchRecord, misc_items::BookRecord, misc_items::KeymRecord, ActorValueRecord,
    ArmorRecord, BodyPartDataRecord, ClassRecord, CombatStyleRecord, ContRecord, CreatureRecord, FurnRecord,
    DialRecord, EffectShaderRecord, EnchantmentRecord, ExplosionRecord, EyesRecord, FactionRecord,
    GlobRecord, GmstRecord, HairRecord, HeadPartRecord, IdleRecord, ImpactDatasetRecord,
    ImpactRecord, InfoRecord, IngredientRecord, LeveledCreatureRecord, LightRecord, LtexRecord,
    LvliRecord, MagicEffectRecord, MesgRecord, MiscRecord, NpcRecord, OtftRecord, ImadRecord,
    ImgsRecord,
    GmstValue, PackRecord, PerkRecord, ProjectileRecord, QuestRecord, RaceRecord, RagdollRecord,
    ScptRecord, SounRecord, SpellRecord, StatRecord, TactRecord, Tes4Header, TextureSetRecord,
    VoiceTypeRecord,
    WeapRecord, AmmoRecord, ClmtRecord, GrasRecord, LgtmRecord, PwatRecord, RegnRecord, TreeRecord,
    WatrRecord, WthrRecord, AspcRecord, MuscRecord, NoteRecord,
};
use crate::subrecord::{parse_subrecords, Subrecord};
use crate::types::{
    FormId, FourCC, REC_ACTI, REC_ALCH, REC_AMMO, REC_ARMO, REC_AVIF, REC_BOOK, REC_BPTD,
    REC_CLAS, REC_CONT, REC_CREA, REC_CSTY, REC_DIAL, REC_DOOR, REC_EFSH, REC_ENCH, REC_EXPL,
    REC_ANIO, REC_EYES, REC_FACT, REC_FURN, REC_GLOB, REC_GMST, REC_HAIR, REC_HDPT, REC_IDLE, REC_INFO, REC_INGR,
    REC_IPCT, REC_IPDS, REC_KEYM, REC_LIGH, REC_LTEX, REC_LVLC, REC_LVLI, REC_MESG, REC_MGEF,
    REC_MISC, REC_MSTT, REC_NPC_, REC_OTFT, REC_PACK, REC_PERK, REC_PROJ, REC_QUST, REC_RACE,
    REC_RGDL, REC_SCOL, REC_SCPT, REC_SOUN, REC_SPEL, REC_STAT, REC_TACT, REC_TERM, REC_TES4,
    REC_TXST,
    REC_VTYP, REC_WEAP, SUB_EDID, SUB_FULL, SUB_MODL, SUB_SCRI, REC_LGTM, REC_CLMT, REC_GRAS, REC_PWAT,
    REC_REGN, REC_TREE, REC_WATR, REC_WTHR, REC_IMAD, REC_IMGS, REC_ASPC, REC_MUSC,
    REC_NOTE,

};

/// 配置元ベースオブジェクトのメタ情報（モデルパス、エディタID、レコード型）。
#[derive(Clone, Debug, PartialEq)]
pub struct BaseObjectInfo {
    pub form_id: FormId,
    pub edid: String,
    /// ゲーム内表示名 (`FULL` サブレコード)。原典の作動プロンプトは
    /// ベースフォームの FULL を表示名に使う (例: プレイペンゲートの
    /// ベース DOOR `CG01PlayPenGateNew` の FULL は "Gate Door")。
    /// FULL を持たないレコードでは空文字列。
    pub full_name: String,
    pub model: String,
    pub record_type: FourCC,
    pub script: Option<FormId>,
}

/// ESM ファイルのエントリ（レコードまたはグループ）。
#[derive(Debug)]
pub enum EsmEntry {
    Record(RecordHeader, Vec<Subrecord>),
    Group(GroupHeader),
}

/// ESM ファイルのエントリのヘッダーのみ（レコードデータ本体は未読）。
/// [`EsmReader::read_next_entry_header`] が返す。
#[derive(Debug)]
pub enum EsmEntryHeader {
    Record(RecordHeader),
    Group(GroupHeader),
}

/// ESM ファイル読み込みリーダー。
pub struct EsmReader<R> {
    pub(crate) reader: R,
    pub header: Tes4Header,
    pub header_record: RecordHeader,
}

impl EsmReader<BufReader<File>> {
    /// ファイルパスを指定して ESM ファイルを開く。
    ///
    pub fn open<P: AsRef<Path>>(path: P) -> io::Result<Self> {
        let file = File::open(path)?;
        let reader = BufReader::new(file);
        Self::new(reader)
    }
}

impl<R: Read + Seek> EsmReader<R> {
    pub fn new(mut reader: R) -> io::Result<Self> {
        // 先頭の TES4 レコードヘッダーを読み込み
        let header_record = RecordHeader::read(&mut reader)?;
        if header_record.type_id != REC_TES4 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected TES4 header, found {:?}", header_record.type_id),
            ));
        }

        // サブレコードをパース
        let subrecords = parse_subrecords(&mut reader, header_record.data_size as usize)?;
        let header = Tes4Header::from_subrecords(&subrecords)?;

        Ok(EsmReader {
            reader,
            header,
            header_record,
        })
    }

    /// 次のエントリのヘッダーを 24 バイト一括で読み、種別を判定する。
    ///
    /// 旧実装はシグネチャ 4 バイトを覗いて 4 バイト巻き戻してから
    /// ヘッダーを読み直しており、エントリ毎に余分なシークが発生して
    /// いた (Step 15)。レコード／グループともヘッダーは 24 バイト
    /// 固定のため、一括読みしてメモリ上でパースする。
    fn read_entry_head(&mut self) -> io::Result<Option<EsmEntryHeader>> {
        let mut buf = [0u8; 24];
        match self.reader.read_exact(&mut buf) {
            Ok(_) => {}
            Err(ref e) if e.kind() == io::ErrorKind::UnexpectedEof => return Ok(None),
            Err(e) => return Err(e),
        }

        let mut cursor = Cursor::new(buf);
        if &buf[0..4] == b"GRUP" {
            let group = GroupHeader::read(&mut cursor)?;
            Ok(Some(EsmEntryHeader::Group(group)))
        } else {
            let record = RecordHeader::read(&mut cursor)?;
            Ok(Some(EsmEntryHeader::Record(record)))
        }
    }

    /// 現在のファイル位置にあるヘッダーがレコードかグループかを判定して読み出す。
    /// ファイル終端に達した場合は `None` を返す。
    pub fn read_next_entry(&mut self) -> io::Result<Option<EsmEntry>> {
        match self.read_entry_head()? {
            None => Ok(None),
            Some(EsmEntryHeader::Group(group)) => Ok(Some(EsmEntry::Group(group))),
            Some(EsmEntryHeader::Record(record)) => {
                let subrecords = self.read_record_data(&record)?;
                Ok(Some(EsmEntry::Record(record, subrecords)))
            }
        }
    }

    /// 次のエントリのヘッダーのみを読み、レコードデータ本体は読み進めない。
    ///
    /// 戻り値がレコードの場合、ストリームはそのレコードのデータ先頭に
    /// 位置している。データが必要なら [`Self::read_record_data`] を、
    /// 不要なら [`Self::skip_record_data`] を続けて呼ぶこと。両者とも
    /// データ末尾に位置を進めるため、従来の [`Self::read_next_entry`]
    /// と走査位置の遷移は一致する。
    ///
    /// 大半のレコードを読み捨てる階層走査 (NAVM 探索など) で、本体の
    /// 展開・サブレコード構築コストを払わないために使う (Step 15)。
    pub fn read_next_entry_header(&mut self) -> io::Result<Option<EsmEntryHeader>> {
        self.read_entry_head()
    }

    /// 現在位置にあるレコードデータ本体を読み飛ばす
    /// ([`Self::read_next_entry_header`] でレコードヘッダーを読んだ直用)。
    pub fn skip_record_data(&mut self, record: &RecordHeader) -> io::Result<()> {
        self.skip_bytes(record.data_size as u64)
    }

    /// `n` バイト読み飛ばす。短距離は読み捨て、長距離はシークで飛ばす。
    ///
    /// `BufReader` への前方シークはバッファを破棄するため、レコード
    /// 単位の小刻みなスキップでは毎回ファイル読み直しが発生する
    /// (Step 15 実測: NAVM 走査 1664 ms の主因)。128 KiB 以下は
    /// バッファ経由で順読みして捨てる方が速く、走査も逐次アクセス
    /// のままになる。ファイル終端を超える場合は読み捨て側が
    /// `UnexpectedEof` を返す (従来のシークは成功扱いだったが、
    /// 実データのレコード／グループは常にファイル内に収まる)。
    fn skip_bytes(&mut self, n: u64) -> io::Result<()> {
        const READ_THROUGH_MAX: u64 = 128 * 1024;
        if n > READ_THROUGH_MAX {
            self.reader.seek(SeekFrom::Current(n as i64))?;
            return Ok(());
        }
        let mut scratch = [0u8; 8192];
        let mut remaining = n;
        while remaining > 0 {
            let chunk = remaining.min(scratch.len() as u64) as usize;
            self.reader.read_exact(&mut scratch[..chunk])?;
            remaining -= chunk as u64;
        }
        Ok(())
    }

    /// レコードデータを読み込み（圧縮されている場合は zlib 展開）。
    pub fn read_record_data(&mut self, record: &RecordHeader) -> io::Result<Vec<Subrecord>> {
        if record.is_compressed() {
            let uncompressed_size = self.reader.read_u32::<LittleEndian>()? as usize;
            let compressed_size = (record.data_size - 4) as usize;

            let mut compressed = vec![0u8; compressed_size];
            self.reader.read_exact(&mut compressed)?;

            let mut decoder = ZlibDecoder::new(Cursor::new(compressed));
            let mut decompressed = Vec::with_capacity(uncompressed_size);
            decoder.read_to_end(&mut decompressed)?;

            let mut cursor = Cursor::new(decompressed);
            parse_subrecords(&mut cursor, uncompressed_size)
        } else {
            parse_subrecords(&mut self.reader, record.data_size as usize)
        }
    }

    /// 現在の読み込みストリーム位置を取得する。
    pub fn stream_position(&mut self) -> io::Result<u64> {
        self.reader.stream_position()
    }

    /// 指定した位置にシークする。
    pub fn seek(&mut self, pos: SeekFrom) -> io::Result<u64> {
        self.reader.seek(pos)
    }

    /// 現在位置から指定バイト数スキップする。
    pub fn skip(&mut self, bytes: u64) -> io::Result<()> {
        self.skip_bytes(bytes)
    }

    /// トップレベルグループを一覧走査する。
    pub fn list_top_groups(&mut self) -> io::Result<Vec<GroupHeader>> {
        // TES4 レコードの直後 (offset: 24 + data_size) にシーク
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        let mut groups = Vec::new();
        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    groups.push(group);
                    // グループ全体のサイズ（ヘッダーの24バイト含む）からヘッダー分をスキップして次のグループへ
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    // グループ外のレコードがあればスキップ
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(groups)
    }

    /// STAT グループを探索し、指定件数（または全件）の StatRecord を読み出す。
    pub fn read_stat_records(&mut self, limit: Option<usize>) -> io::Result<Vec<StatRecord>> {
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        let mut stats = Vec::new();

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_STAT) {
                        // STAT グループ内に進入
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                if let EsmEntry::Record(header, subrecords) = inner {
                                    if header.type_id == REC_STAT {
                                        stats.push(StatRecord::from_record(&header, &subrecords)?);
                                        if let Some(lim) = limit {
                                            if stats.len() >= lim {
                                                return Ok(stats);
                                            }
                                        }
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        return Ok(stats);
                    } else {
                        // 目的以外のグループはスキップ
                        let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                        self.skip(remaining)?;
                    }
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(stats)
    }

    /// 全 STAT レコードを FormId をキーとする HashMap として読み出す。
    pub fn read_stat_map(&mut self) -> io::Result<HashMap<FormId, StatRecord>> {
        let stats = self.read_stat_records(None)?;
        let mut map = HashMap::with_capacity(stats.len());
        for stat in stats {
            map.insert(stat.form_id, stat);
        }
        Ok(map)
    }

    /// LIGH グループ内の全 LightRecord を走査して取得する。
    pub fn read_light_records(&mut self, limit: Option<usize>) -> io::Result<Vec<LightRecord>> {
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        let mut lights = Vec::new();

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_LIGH) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                if let EsmEntry::Record(header, subrecords) = inner {
                                    if header.type_id == REC_LIGH {
                                        lights
                                            .push(LightRecord::from_record(&header, &subrecords)?);
                                        if let Some(lim) = limit {
                                            if lights.len() >= lim {
                                                return Ok(lights);
                                            }
                                        }
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        return Ok(lights);
                    } else {
                        let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                        self.skip(remaining)?;
                    }
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(lights)
    }

    /// 全 LIGH レコードを FormId をキーとする HashMap として読み出す。
    pub fn read_light_map(&mut self) -> io::Result<HashMap<FormId, LightRecord>> {
        let lights = self.read_light_records(None)?;
        let mut map = HashMap::with_capacity(lights.len());
        for light in lights {
            map.insert(light.form_id, light);
        }
        Ok(map)
    }

    /// LTEX グループ内の全 LtexRecord を走査して取得する。
    /// 参照元: `references/openmw/components/esm4/loadltex.hpp`, `loadltex.cpp`
    pub fn read_ltex_records(&mut self, limit: Option<usize>) -> io::Result<Vec<LtexRecord>> {
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        let mut textures = Vec::new();

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_LTEX) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                if let EsmEntry::Record(header, subrecords) = inner {
                                    if header.type_id == REC_LTEX {
                                        textures.push(LtexRecord::read(&header, &subrecords)?);
                                        if let Some(lim) = limit {
                                            if textures.len() >= lim {
                                                return Ok(textures);
                                            }
                                        }
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        return Ok(textures);
                    } else {
                        let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                        self.skip(remaining)?;
                    }
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(textures)
    }

    /// 全 LTEX レコードを FormId をキーとする HashMap として読み出す。
    pub fn read_ltex_map(&mut self) -> io::Result<HashMap<FormId, LtexRecord>> {
        let textures = self.read_ltex_records(None)?;
        let mut map = HashMap::with_capacity(textures.len());
        for tex in textures {
            map.insert(tex.form_id, tex);
        }
        Ok(map)
    }

    /// TXST グループ内の全 TextureSetRecord を走査して取得する。
    /// 参照元: `references/openmw/components/esm4/loadtxst.hpp`, `loadtxst.cpp`
    pub fn read_txst_records(&mut self, limit: Option<usize>) -> io::Result<Vec<TextureSetRecord>> {
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        let mut textures = Vec::new();

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_TXST) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                if let EsmEntry::Record(header, subrecords) = inner {
                                    if header.type_id == REC_TXST {
                                        textures
                                            .push(TextureSetRecord::read(&header, &subrecords)?);
                                        if let Some(lim) = limit {
                                            if textures.len() >= lim {
                                                return Ok(textures);
                                            }
                                        }
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        return Ok(textures);
                    } else {
                        let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                        self.skip(remaining)?;
                    }
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(textures)
    }

    /// 全 TXST レコードを FormId をキーとする HashMap として読み出す。
    pub fn read_txst_map(&mut self) -> io::Result<HashMap<FormId, TextureSetRecord>> {
        let textures = self.read_txst_records(None)?;
        let mut map = HashMap::with_capacity(textures.len());
        for tex in textures {
            map.insert(tex.form_id, tex);
        }
        Ok(map)
    }

    /// LTEX と TXST を一括走査し、LTEX の FormId から (diffuse, normal_map) のファイルパスを取得できるマップを構築する。
    pub fn read_landscape_texture_map(&mut self) -> io::Result<HashMap<FormId, (String, String)>> {
        let ltex_map = self.read_ltex_map()?;
        let txst_map = self.read_txst_map()?;

        let mut result = HashMap::with_capacity(ltex_map.len());
        for (ltex_id, ltex) in ltex_map {
            if let Some(txst) = txst_map.get(&ltex.texture_set) {
                result.insert(ltex_id, (txst.diffuse.clone(), txst.normal_map.clone()));
            } else if !ltex.texture_path.is_empty() {
                let norm = ltex.texture_path.replace(".dds", "_n.dds");
                result.insert(ltex_id, (ltex.texture_path.clone(), norm));
            }
        }

        Ok(result)
    }

    /// STAT, SCOL, DOOR, ACTI, FURN, CONT, MSTT, TERM など
    /// 3D モデル (MODL) を保持するすべての基本レコードを一括走査してマップを構築する。
    pub fn read_all_models_map(&mut self) -> io::Result<HashMap<FormId, BaseObjectInfo>> {
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        let target_types = [
            REC_STAT, REC_SCOL, REC_DOOR, REC_ACTI, REC_FURN, REC_CONT, REC_MSTT, REC_TERM,
            REC_LIGH, REC_MISC, REC_BOOK, REC_ALCH, REC_KEYM, REC_WEAP, REC_AMMO, REC_ARMO,
            REC_TACT, REC_NOTE,
        ];

        let mut map = HashMap::new();

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if let Some(rtype) = group.target_record_type() {
                        if target_types.contains(&rtype) {
                            let group_end = self.reader.stream_position()?
                                + (group.group_size as u64 - GroupHeader::SIZE as u64);
                            while self.reader.stream_position()? < group_end {
                                if let Some(inner) = self.read_next_entry()? {
                                    if let EsmEntry::Record(header, subrecords) = inner {
                                        let mut edid = String::new();
                                        let mut full_name = String::new();
                                        let mut model = String::new();
                                        let mut script = None;
                                        for sub in &subrecords {
                                            if sub.type_id == SUB_EDID {
                                                edid = sub.as_string();
                                            } else if sub.type_id == SUB_FULL {
                                                full_name = sub.as_string();
                                            } else if sub.type_id == SUB_MODL {
                                                model = sub.as_string();
                                            } else if sub.type_id == SUB_SCRI {
                                                if let Ok(id) = sub.as_form_id() {
                                                    script = Some(id);
                                                }
                                            }
                                        }
                                        // モデルを持たないレコードも、
                                        // スクリプトを持つものは収録する:
                                        // トリガー体積の ACTI 等は MODL を
                                        // 持たず、従来はこの表から漏れて
                                        // ベーススクリプトのアタッチが
                                        // 一切できなかった (実測:
                                        // CG02PlayerPictureTrigger の
                                        // ACTI 0x000C6DE1 は EDID/OBND/
                                        // SCRI/VNAM のみ)。モデル解決の
                                        // 消費者は model の空を従来の
                                        // 「表に無い」場合と同様に扱う。
                                        if !model.is_empty() || script.is_some() {
                                            map.insert(
                                                header.form_id,
                                                BaseObjectInfo {
                                                    form_id: header.form_id,
                                                    edid,
                                                    full_name,
                                                    model,
                                                    record_type: header.type_id,
                                                    script,
                                                },
                                            );
                                        }
                                    }
                                } else {
                                    break;
                                }
                            }
                            continue;
                        }
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(map)
    }

    /// ESM 内の NPC_ (NPC定義)、ARMO (防具定義)、OTFT (衣装定義)、HAIR (髪型定義) を一括収集する。
    pub fn read_npc_and_armor_map(
        &mut self,
    ) -> io::Result<(
        HashMap<FormId, NpcRecord>,
        HashMap<FormId, ArmorRecord>,
        HashMap<FormId, OtftRecord>,
        HashMap<FormId, HairRecord>,
        HashMap<FormId, LvliRecord>,
    )> {
        let mut npcs = HashMap::new();
        let mut armors = HashMap::new();
        let mut outfits = HashMap::new();
        let mut hairs = HashMap::new();
        let mut lvlis = HashMap::new();

        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    let rtype = group.target_record_type();
                    if rtype == Some(REC_NPC_)
                        || rtype == Some(REC_ARMO)
                        || rtype == Some(REC_OTFT)
                        || rtype == Some(REC_HAIR)
                        || rtype == Some(REC_LVLI)
                    {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_NPC_ {
                                            if let Ok(npc) = NpcRecord::from_record(&header, &subs)
                                            {
                                                npcs.insert(header.form_id, npc);
                                            }
                                        } else if header.type_id == REC_ARMO {
                                            if let Ok(armor) =
                                                ArmorRecord::from_record(&header, &subs)
                                            {
                                                armors.insert(header.form_id, armor);
                                            }
                                        } else if header.type_id == REC_OTFT {
                                            if let Ok(otft) =
                                                OtftRecord::from_record(&header, &subs)
                                            {
                                                outfits.insert(header.form_id, otft);
                                            }
                                        } else if header.type_id == REC_HAIR {
                                            if let Ok(hair) =
                                                HairRecord::from_record(&header, &subs)
                                            {
                                                hairs.insert(header.form_id, hair);
                                            }
                                        } else if header.type_id == REC_LVLI {
                                            if let Ok(lvli) =
                                                LvliRecord::from_record(&header, &subs)
                                            {
                                                lvlis.insert(header.form_id, lvli);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok((npcs, armors, outfits, hairs, lvlis))
    }

    /// 指定したレコード種別のトップレベルグループを走査し、
    /// (ヘッダー, サブレコード列) を出現順に収集する汎用ヘルパー。
    fn collect_typed_records(
        &mut self,
        wanted: &[FourCC],
    ) -> io::Result<Vec<(RecordHeader, Vec<Subrecord>)>> {
        let mut out = Vec::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    let rtype = group.target_record_type();
                    if rtype.is_some_and(|t| wanted.contains(&t)) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            match self.read_next_entry()? {
                                Some(EsmEntry::Record(header, subs)) => {
                                    out.push((header, subs));
                                }
                                Some(EsmEntry::Group(child_group)) => {
                                    let skip = child_group.group_size as u64
                                        - GroupHeader::SIZE as u64;
                                    self.skip(skip)?;
                                }
                                None => break,
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(out)
    }

    /// ESM 内の CREA (クリーチャー)、LVLC (レベルドクリーチャー)、
    /// RGDL (ラグドール) を一括収集する。
    pub fn read_creature_maps(
        &mut self,
    ) -> io::Result<(
        HashMap<FormId, CreatureRecord>,
        HashMap<FormId, LeveledCreatureRecord>,
        HashMap<FormId, RagdollRecord>,
    )> {
        let mut creatures = HashMap::new();
        let mut leveled = HashMap::new();
        let mut ragdolls = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[REC_CREA, REC_LVLC, REC_RGDL])? {
            if header.type_id == REC_CREA {
                if let Ok(rec) = CreatureRecord::from_record(&header, &subs) {
                    creatures.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_LVLC {
                if let Ok(rec) = LeveledCreatureRecord::from_record(&header, &subs) {
                    leveled.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_RGDL {
                if let Ok(rec) = RagdollRecord::from_record(&header, &subs) {
                    ragdolls.insert(header.form_id, rec);
                }
            }
        }
        Ok((creatures, leveled, ragdolls))
    }

    /// ESM 内のキャラクター系レコード (RACE, AVIF, PERK, FACT, CLAS, EYES,
    /// HDPT, VTYP) を一括収集する (Phase 9)。
    #[allow(clippy::type_complexity)]
    pub fn read_character_maps(
        &mut self,
    ) -> io::Result<(
        HashMap<FormId, RaceRecord>,
        HashMap<FormId, ActorValueRecord>,
        HashMap<FormId, PerkRecord>,
        HashMap<FormId, FactionRecord>,
        HashMap<FormId, ClassRecord>,
        HashMap<FormId, EyesRecord>,
        HashMap<FormId, HeadPartRecord>,
        HashMap<FormId, VoiceTypeRecord>,
    )> {
        let mut races = HashMap::new();
        let mut actor_values = HashMap::new();
        let mut perks = HashMap::new();
        let mut factions = HashMap::new();
        let mut classes = HashMap::new();
        let mut eyes = HashMap::new();
        let mut head_parts = HashMap::new();
        let mut voice_types = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[
            REC_RACE, REC_AVIF, REC_PERK, REC_FACT, REC_CLAS, REC_EYES, REC_HDPT, REC_VTYP,
        ])? {
            match header.type_id {
                t if t == REC_RACE => {
                    if let Ok(rec) = RaceRecord::from_record(&header, &subs) {
                        races.insert(header.form_id, rec);
                    }
                }
                t if t == REC_AVIF => {
                    if let Ok(rec) = ActorValueRecord::from_record(&header, &subs) {
                        actor_values.insert(header.form_id, rec);
                    }
                }
                t if t == REC_PERK => {
                    if let Ok(rec) = PerkRecord::from_record(&header, &subs) {
                        perks.insert(header.form_id, rec);
                    }
                }
                t if t == REC_FACT => {
                    if let Ok(rec) = FactionRecord::from_record(&header, &subs) {
                        factions.insert(header.form_id, rec);
                    }
                }
                t if t == REC_CLAS => {
                    if let Ok(rec) = ClassRecord::from_record(&header, &subs) {
                        classes.insert(header.form_id, rec);
                    }
                }
                t if t == REC_EYES => {
                    if let Ok(rec) = EyesRecord::from_record(&header, &subs) {
                        eyes.insert(header.form_id, rec);
                    }
                }
                t if t == REC_HDPT => {
                    if let Ok(rec) = HeadPartRecord::from_record(&header, &subs) {
                        head_parts.insert(header.form_id, rec);
                    }
                }
                t if t == REC_VTYP => {
                    if let Ok(rec) = VoiceTypeRecord::from_record(&header, &subs) {
                        voice_types.insert(header.form_id, rec);
                    }
                }
                _ => {}
            }
        }
        Ok((
            races,
            actor_values,
            perks,
            factions,
            classes,
            eyes,
            head_parts,
            voice_types,
        ))
    }

    /// ESM 内の会話アクティベーター (TACT) を一括収集する (Phase 11a)。
    pub fn read_talking_activator_map(
        &mut self,
    ) -> io::Result<HashMap<FormId, TactRecord>> {
        let mut tacts = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[REC_TACT])? {
            if let Ok(rec) = TactRecord::from_record(&header, &subs) {
                tacts.insert(header.form_id, rec);
            }
        }
        Ok(tacts)
    }

    /// ESM 内の効果系レコード (SPEL, MGEF, ENCH, EFSH, ALCH, INGR) を
    /// 一括収集する (Phase 10a)。
    #[allow(clippy::type_complexity)]
    pub fn read_effect_maps(
        &mut self,
    ) -> io::Result<(
        HashMap<FormId, SpellRecord>,
        HashMap<FormId, MagicEffectRecord>,
        HashMap<FormId, EnchantmentRecord>,
        HashMap<FormId, EffectShaderRecord>,
        HashMap<FormId, AlchRecord>,
        HashMap<FormId, IngredientRecord>,
    )> {
        let mut spells = HashMap::new();
        let mut magic_effects = HashMap::new();
        let mut enchantments = HashMap::new();
        let mut effect_shaders = HashMap::new();
        let mut ingestibles = HashMap::new();
        let mut ingredients = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[
            REC_SPEL, REC_MGEF, REC_ENCH, REC_EFSH, REC_ALCH, REC_INGR,
        ])? {
            match header.type_id {
                t if t == REC_SPEL => {
                    if let Ok(rec) = SpellRecord::from_record(&header, &subs) {
                        spells.insert(header.form_id, rec);
                    }
                }
                t if t == REC_MGEF => {
                    if let Ok(rec) = MagicEffectRecord::from_record(&header, &subs) {
                        magic_effects.insert(header.form_id, rec);
                    }
                }
                t if t == REC_ENCH => {
                    if let Ok(rec) = EnchantmentRecord::from_record(&header, &subs) {
                        enchantments.insert(header.form_id, rec);
                    }
                }
                t if t == REC_EFSH => {
                    if let Ok(rec) = EffectShaderRecord::from_record(&header, &subs) {
                        effect_shaders.insert(header.form_id, rec);
                    }
                }
                t if t == REC_ALCH => {
                    if let Ok(rec) = AlchRecord::parse(&header, &subs) {
                        ingestibles.insert(header.form_id, rec);
                    }
                }
                t if t == REC_INGR => {
                    if let Ok(rec) = IngredientRecord::from_record(&header, &subs) {
                        ingredients.insert(header.form_id, rec);
                    }
                }
                _ => {}
            }
        }
        Ok((
            spells,
            magic_effects,
            enchantments,
            effect_shaders,
            ingestibles,
            ingredients,
        ))
    }



    /// メディア系レコード (MUSC / NOTE / TACT / ASPC) を全件収集する
    /// (Phase 11b で追加)。これらは従来どの収集関数にも含まれておらず、
    /// パースされずに捨てられていた。
    #[allow(clippy::type_complexity)]
    pub fn read_media_maps(
        &mut self,
    ) -> io::Result<(
        HashMap<FormId, MuscRecord>,
        HashMap<FormId, NoteRecord>,
        HashMap<FormId, TactRecord>,
        HashMap<FormId, AspcRecord>,
    )> {
        let mut musc = HashMap::new();
        let mut note = HashMap::new();
        let mut tact = HashMap::new();
        let mut aspc = HashMap::new();
        for (header, subs) in
            self.collect_typed_records(&[REC_MUSC, REC_NOTE, REC_TACT, REC_ASPC])?
        {
            match header.type_id {
                t if t == REC_MUSC => {
                    if let Ok(rec) = MuscRecord::parse(&header, &subs) {
                        musc.insert(header.form_id, rec);
                    }
                }
                t if t == REC_NOTE => {
                    if let Ok(rec) = NoteRecord::parse(&header, &subs) {
                        note.insert(header.form_id, rec);
                    }
                }
                t if t == REC_TACT => {
                    if let Ok(rec) = TactRecord::parse(&header, &subs) {
                        tact.insert(header.form_id, rec);
                    }
                }
                t if t == REC_ASPC => {
                    if let Ok(rec) = AspcRecord::parse(&header, &subs) {
                        aspc.insert(header.form_id, rec);
                    }
                }
                _ => {}
            }
        }
        Ok((musc, note, tact, aspc))
    }

    /// ESM 内の環境系レコード (WTHR, CLMT, WATR, PWAT, REGN, LGTM, GRAS,
    /// TREE) を一括収集する (Phase 10b)。
    #[allow(clippy::type_complexity)]
    pub fn read_environment_maps(
        &mut self,
    ) -> io::Result<(
        HashMap<FormId, WthrRecord>,
        HashMap<FormId, ClmtRecord>,
        HashMap<FormId, WatrRecord>,
        HashMap<FormId, PwatRecord>,
        HashMap<FormId, RegnRecord>,
        HashMap<FormId, LgtmRecord>,
        HashMap<FormId, GrasRecord>,
        HashMap<FormId, TreeRecord>,
    )> {
        let mut weathers = HashMap::new();
        let mut climates = HashMap::new();
        let mut waters = HashMap::new();
        let mut placeable_waters = HashMap::new();
        let mut regions = HashMap::new();
        let mut lighting_templates = HashMap::new();
        let mut grasses = HashMap::new();
        let mut trees = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[
            REC_WTHR, REC_CLMT, REC_WATR, REC_PWAT, REC_REGN, REC_LGTM, REC_GRAS, REC_TREE,
        ])? {
            match header.type_id {
                t if t == REC_WTHR => {
                    if let Ok(rec) = WthrRecord::from_record(&header, &subs) {
                        weathers.insert(header.form_id, rec);
                    }
                }
                t if t == REC_CLMT => {
                    if let Ok(rec) = ClmtRecord::from_record(&header, &subs) {
                        climates.insert(header.form_id, rec);
                    }
                }
                t if t == REC_WATR => {
                    if let Ok(rec) = WatrRecord::from_record(&header, &subs) {
                        waters.insert(header.form_id, rec);
                    }
                }
                t if t == REC_PWAT => {
                    if let Ok(rec) = PwatRecord::from_record(&header, &subs) {
                        placeable_waters.insert(header.form_id, rec);
                    }
                }
                t if t == REC_REGN => {
                    if let Ok(rec) = RegnRecord::from_record(&header, &subs) {
                        regions.insert(header.form_id, rec);
                    }
                }
                t if t == REC_LGTM => {
                    if let Ok(rec) = LgtmRecord::from_record(&header, &subs) {
                        lighting_templates.insert(header.form_id, rec);
                    }
                }
                t if t == REC_GRAS => {
                    if let Ok(rec) = GrasRecord::from_record(&header, &subs) {
                        grasses.insert(header.form_id, rec);
                    }
                }
                t if t == REC_TREE => {
                    if let Ok(rec) = TreeRecord::from_record(&header, &subs) {
                        trees.insert(header.form_id, rec);
                    }
                }
                _ => {}
            }
        }
        Ok((
            weathers,
            climates,
            waters,
            placeable_waters,
            regions,
            lighting_templates,
            grasses,
            trees,
        ))
    }

    /// ESM 内の戦闘系レコード (PROJ, EXPL, IPCT, IPDS, CSTY, BPTD) を一括収集する。
    #[allow(clippy::type_complexity)]
    pub fn read_combat_maps(
        &mut self,
    ) -> io::Result<(
        HashMap<FormId, ProjectileRecord>,
        HashMap<FormId, ExplosionRecord>,
        HashMap<FormId, ImpactRecord>,
        HashMap<FormId, ImpactDatasetRecord>,
        HashMap<FormId, CombatStyleRecord>,
        HashMap<FormId, BodyPartDataRecord>,
    )> {
        let mut projectiles = HashMap::new();
        let mut explosions = HashMap::new();
        let mut impacts = HashMap::new();
        let mut impact_datasets = HashMap::new();
        let mut combat_styles = HashMap::new();
        let mut body_parts = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[
            REC_PROJ, REC_EXPL, REC_IPCT, REC_IPDS, REC_CSTY, REC_BPTD,
        ])? {
            if header.type_id == REC_PROJ {
                if let Ok(rec) = ProjectileRecord::from_record(&header, &subs) {
                    projectiles.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_EXPL {
                if let Ok(rec) = ExplosionRecord::from_record(&header, &subs) {
                    explosions.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_IPCT {
                if let Ok(rec) = ImpactRecord::from_record(&header, &subs) {
                    impacts.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_IPDS {
                if let Ok(rec) = ImpactDatasetRecord::from_record(&header, &subs) {
                    impact_datasets.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_CSTY {
                if let Ok(rec) = CombatStyleRecord::from_record(&header, &subs) {
                    combat_styles.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_BPTD {
                if let Ok(rec) = BodyPartDataRecord::from_record(&header, &subs) {
                    body_parts.insert(header.form_id, rec);
                }
            }
        }
        Ok((
            projectiles,
            explosions,
            impacts,
            impact_datasets,
            combat_styles,
            body_parts,
        ))
    }
    /// ESM 内の GMST レコードを EDID (大文字正規化) キーで収集する。
    /// 値は `GmstValue` として保持する (統合ラウンド3で Phase 7 の値マップと
    /// Phase 9 のレコードマップを一本化: キー正規化は Phase 9 方式、
    /// 値の射影は Phase 7 方式)。
    pub fn read_gmst_map(&mut self) -> io::Result<HashMap<String, GmstValue>> {
        let mut map = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[REC_GMST])? {
            if let Ok(rec) = GmstRecord::parse(&header, &subs) {
                if !rec.edid.is_empty() {
                    map.insert(rec.edid.to_ascii_uppercase(), rec.value.clone());
                }
            }
        }
        Ok(map)
    }

    /// ESM 内の GLOB レコードを FormID キーで収集する (Step 13: ゲーム時計の
    /// 初期値ロード用)。GLOB は ScriptVm のグローバル変数ストアの初期値であり、
    /// 原典では GameClock (FUN_006e28b0) が 6 つの GLOB レコードへのポインタを
    /// 保持して読み書きする (f3blk_006e0000_o2.cpp)。
    pub fn read_glob_map(&mut self) -> io::Result<HashMap<FormId, GlobRecord>> {
        let mut map = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[REC_GLOB])? {
            if let Ok(rec) = GlobRecord::parse(&header, &subs) {
                map.insert(header.form_id, rec);
            }
        }
        Ok(map)
    }

    /// ESM 内の WEAP / AMMO を一括収集する (Phase 7)。
    pub fn read_weapon_maps(
        &mut self,
    ) -> io::Result<(HashMap<FormId, WeapRecord>, HashMap<FormId, AmmoRecord>)> {
        let mut weapons = HashMap::new();
        let mut ammos = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[REC_WEAP, REC_AMMO])? {
            if header.type_id == REC_WEAP {
                if let Ok(rec) = WeapRecord::parse(&header, &subs) {
                    weapons.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_AMMO {
                if let Ok(rec) = AmmoRecord::parse(&header, &subs) {
                    ammos.insert(header.form_id, rec);
                }
            }
        }
        Ok((weapons, ammos))
    }

    /// ESM 内の FLST (`BGSListForm`) を収集し、`LNAM` 要素の FormID 列を返す。
    /// 参照: `OpenFallout3-source/src/fallout_shared/modelloader_weapon_declarations.h:289` (`REPL` -> `FLST`)
    pub fn read_form_list_map(&mut self) -> io::Result<HashMap<FormId, Vec<FormId>>> {
        let mut lists = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[FourCC(*b"FLST")])? {
            let mut entries = Vec::new();
            for sub in subs {
                if &sub.type_id.0 == b"LNAM" && sub.data.len() >= 4 {
                    let id = FormId(u32::from_le_bytes([
                        sub.data[0],
                        sub.data[1],
                        sub.data[2],
                        sub.data[3],
                    ]));
                    if id.0 != 0 {
                        entries.push(id);
                    }
                }
            }
            lists.insert(header.form_id, entries);
        }
        Ok(lists)
    }


    /// ESM 内の IMGS / IMAD を一括収集する (Phase 10c)。
    pub fn read_image_space_maps(
        &mut self,
    ) -> io::Result<(HashMap<FormId, ImgsRecord>, HashMap<FormId, ImadRecord>)> {
        let mut imgs = HashMap::new();
        let mut imads = HashMap::new();
        for (header, subs) in self.collect_typed_records(&[REC_IMGS, REC_IMAD])? {
            if header.type_id == REC_IMGS {
                if let Ok(rec) = ImgsRecord::from_record(&header, &subs) {
                    imgs.insert(header.form_id, rec);
                }
            } else if header.type_id == REC_IMAD {
                if let Ok(rec) = ImadRecord::from_record(&header, &subs) {
                    imads.insert(header.form_id, rec);
                }
            }
        }
        Ok((imgs, imads))
    }

    /// 全てのスクリプトレコード (SCPT) を一括走査して FormID -> ScptRecord マップを構築する。
    pub fn read_all_scripts_map(&mut self) -> io::Result<HashMap<FormId, ScptRecord>> {
        let mut scripts = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_SCPT) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_SCPT {
                                            if let Ok(scpt) = ScptRecord::parse(&header, &subs) {
                                                scripts.insert(header.form_id, scpt);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(scripts)
    }

    /// 全ての NavMesh レコード (NAVM) を一括走査して FormID -> NavMeshRecord マップを構築する。
    ///
    /// 実データの NAVM は CELL / WRLD 階層の奥 (セルブロック → サブブロック →
    /// セル子グループ → 一時子グループ) に格納されるため、グループを全て
    /// 再帰的に降下する。旧実装はブロックグループ (type 2/3/4/5) を丸ごと
    /// スキップしていたため、実データでは 0 件しか読み込めなかった。
    /// トップレベルグループのうち NAVM を含み得ないもの (CELL / WRLD / NAVM
    /// 以外) だけは本体をスキップして高速化する。
    ///
    /// 走査はヘッダーのみで行い (Step 15)、NAVM 以外のレコードデータは
    /// 展開・パースせずに読み飛ばす。旧実装は階層内の全レコード
    /// (Fallout3.esm では CELL / WRLD 配下の REFR 等の大半) を
    /// `read_next_entry` で全文パースして捨てており、起動時マスター
    /// ロードの支配的コストだった (VM 実測: release 5.07 秒 / debug
    /// 18.2 秒、他パス合計より大きい)。走査順序と収集対象は従来と
    /// 同一であり、得られるマップは変わらない。
    pub fn read_all_navmeshes_map(
        &mut self,
    ) -> io::Result<HashMap<FormId, crate::records::navm::NavMeshRecord>> {
        let mut navms = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        // 現在開いているグループの終端位置スタック (深さ = スタック長)。
        let mut group_ends: Vec<u64> = Vec::new();
        // 現在位置は消費バイト数の加算で追跡する (Step 15)。旧実装は
        // エントリ毎に stream_position() を呼んでおり、74.8 万エントリ
        // の走査ではその呼び出し自体が支配的だった。ヘッダーは 24
        // バイト固定、レコード本体は data_size バイトという形式上の
        // 不変条件から、位置は実シーク結果と常に一致する。
        let mut pos = start_pos;
        loop {
            // 終端に達したグループを畳む。
            while group_ends.last().is_some_and(|&end| pos >= end) {
                group_ends.pop();
            }

            let Some(entry) = self.read_next_entry_header()? else {
                break;
            };
            match entry {
                EsmEntryHeader::Group(group) => {
                    pos += GroupHeader::SIZE as u64;
                    let group_end =
                        pos + (group.group_size as u64 - GroupHeader::SIZE as u64);
                    if group_ends.is_empty() {
                        // トップレベル: NAVM を含み得る階層だけへ降下する。
                        match group.target_record_type() {
                            Some(crate::types::REC_CELL)
                            | Some(crate::types::REC_WRLD)
                            | Some(crate::types::REC_NAVM) => {
                                group_ends.push(group_end);
                            }
                            _ => {
                                let remaining = group_end.saturating_sub(pos);
                                self.skip(remaining)?;
                                pos = group_end;
                            }
                        }
                    } else {
                        group_ends.push(group_end);
                    }
                }
                EsmEntryHeader::Record(rec) => {
                    pos += RecordHeader::SIZE as u64 + rec.data_size as u64;
                    if rec.type_id == crate::types::REC_NAVM {
                        let subs = self.read_record_data(&rec)?;
                        if let Ok(navm) =
                            crate::records::navm::NavMeshRecord::from_record(&rec, &subs)
                        {
                            navms.insert(rec.form_id, navm);
                        }
                    } else {
                        self.skip_record_data(&rec)?;
                    }
                }
            }
        }

        Ok(navms)
    }

    /// 全てのクエストレコード (QUST) を一括走査して FormID -> QuestRecord マップを構築する。
    pub fn read_all_quests_map(&mut self) -> io::Result<HashMap<FormId, QuestRecord>> {
        let mut quests = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_QUST) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_QUST {
                                            if let Ok(qust) =
                                                QuestRecord::parse(header.form_id, &subs)
                                            {
                                                quests.insert(header.form_id, qust);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(quests)
    }

    /// 全ての AI パッケージレコード (PACK) を一括走査して FormID -> PackRecord マップを構築する。
    pub fn read_all_packages_map(&mut self) -> io::Result<HashMap<FormId, PackRecord>> {
        let mut packages = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_PACK) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_PACK {
                                            if let Ok(pack) = PackRecord::parse(
                                                header.form_id,
                                                header.flags,
                                                &subs,
                                            ) {
                                                packages.insert(header.form_id, pack);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(packages)
    }

    /// 全ての Idle アニメーションレコード (IDLE) を一括走査して FormID -> IdleRecord マップを構築する。
    /// PACK の `IDLA` (Idle Collection) から参照されるレコード群。
    /// ESM 内の全 ANIO (AnimObject) レコードを走査し、`IDLE FormID (DATA) -> MODL パス一覧` の辞書を返す。
    /// 同一 IDLE に複数の ANIO (例: `LooseTakePhotoA` 0x00059C6F の `aoCamera.NIF` と `CameraFlash.NIF`) が
    /// 紐づくため 1 対多で保持する。
    pub fn read_all_anios_map(&mut self) -> io::Result<HashMap<FormId, Vec<String>>> {
        let mut out: HashMap<FormId, Vec<String>> = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_ANIO) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                if let EsmEntry::Record(header, subs) = inner {
                                    if header.type_id == REC_ANIO {
                                        let mut modl = String::new();
                                        let mut idle_fid = None;
                                        for sub in &subs {
                                            if sub.type_id == SUB_MODL {
                                                modl = sub.as_string().trim_end_matches('\0').to_string();
                                            } else if sub.type_id == crate::types::SUB_DATA && sub.data.len() >= 4 {
                                                let id = u32::from_le_bytes([
                                                    sub.data[0],
                                                    sub.data[1],
                                                    sub.data[2],
                                                    sub.data[3],
                                                ]);
                                                if id != 0 {
                                                    idle_fid = Some(FormId(id));
                                                }
                                            }
                                        }
                                        if let Some(fid) = idle_fid {
                                            if !modl.is_empty() {
                                                let entry = out.entry(fid).or_default();
                                                if !entry.iter().any(|p| p.eq_ignore_ascii_case(&modl)) {
                                                    entry.push(modl);
                                                }
                                            }
                                        }
                                    }
                                }
                            }
                        }
                    } else {
                        self.reader.seek(SeekFrom::Current(
                            group.group_size as i64 - GroupHeader::SIZE as i64,
                        ))?;
                    }
                }
                EsmEntry::Record(_, _) => {}
            }
        }
        Ok(out)
    }

    pub fn read_all_idles_map(&mut self) -> io::Result<HashMap<FormId, IdleRecord>> {
        let mut idles = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_IDLE) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_IDLE {
                                            let rec = IdleRecord::parse(
                                                header.form_id,
                                                header.flags,
                                                &subs,
                                            )?;
                                            idles.insert(header.form_id, rec);
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(idles)
    }

    /// 全てのメッセージレコード (MESG) を一括走査して FormID -> MesgRecord マップを構築する。
    pub fn read_all_messages_map(&mut self) -> io::Result<HashMap<FormId, MesgRecord>> {
        let mut messages = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_MESG) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_MESG {
                                            if let Ok(mesg) = MesgRecord::parse(&header, &subs) {
                                                messages.insert(header.form_id, mesg);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(messages)
    }

    /// 全てのコンテナレコード (CONT) を一括走査して FormID -> ContRecord マップを構築する。
    ///
    /// コンテナメニュー (S-GUI-22) が配置コンテナの初期中身 (CNTO) と
    /// 表示名 (FULL) を引くための供給源。走査方式は
    /// [`Self::read_all_messages_map`] と同じグループ走査。
    pub fn read_container_map(&mut self) -> io::Result<HashMap<FormId, ContRecord>> {
        let mut containers = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_CONT) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_CONT {
                                            if let Ok(cont) = ContRecord::parse(&header, &subs) {
                                                containers.insert(header.form_id, cont);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(containers)
    }

    /// 全ての家具レコード (FURN) を一括走査して FormID -> FurnRecord マップを構築する。
    /// 原典 `FUN_004add50` (`MNAM` 有効マーカービットマスク) の供給源。
    pub fn read_furniture_map(&mut self) -> io::Result<HashMap<FormId, FurnRecord>> {
        let mut furniture = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_FURN) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_FURN {
                                            if let Ok(furn) = FurnRecord::parse(&header, &subs) {
                                                furniture.insert(header.form_id, furn);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(furniture)
    }

    /// アイテム詳細レコード (MISC / BOOK / KEYM) を一括走査する。
    ///
    /// 戻り値: (MISC マップ, BOOK マップ, KEYM マップ)。いずれも
    /// DATA に価値と重量を持つため、コンテナメニューや Pip-Boy の
    /// 重量/価値表示の供給源になる (従来は専用マップが無く、これらの
    /// 種別は重量/価値 0 で表示されていた)。走査方式は
    /// [`Self::read_all_messages_map`] と同じグループ走査で、対象
    /// グループだけを拾う。
    pub fn read_item_detail_maps(
        &mut self,
    ) -> io::Result<(
        HashMap<FormId, MiscRecord>,
        HashMap<FormId, BookRecord>,
        HashMap<FormId, KeymRecord>,
    )> {
        let mut misc_map = HashMap::new();
        let mut book_map = HashMap::new();
        let mut keym_map = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    let target = group.target_record_type();
                    if target == Some(REC_MISC) || target == Some(REC_BOOK) || target == Some(REC_KEYM) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_MISC {
                                            if let Ok(rec) = MiscRecord::parse(&header, &subs) {
                                                misc_map.insert(header.form_id, rec);
                                            }
                                        } else if header.type_id == REC_BOOK {
                                            if let Ok(rec) = BookRecord::parse(&header, &subs) {
                                                book_map.insert(header.form_id, rec);
                                            }
                                        } else if header.type_id == REC_KEYM {
                                            if let Ok(rec) = KeymRecord::parse(&header, &subs) {
                                                keym_map.insert(header.form_id, rec);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok((misc_map, book_map, keym_map))
    }

    /// 全てのサウンドレコード (SOUN) を一括走査して FormID -> SounRecord マップを構築する。
    pub fn read_all_sounds_map(&mut self) -> io::Result<HashMap<FormId, SounRecord>> {
        let mut sounds = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_SOUN) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(header, subs) => {
                                        if header.type_id == REC_SOUN {
                                            if let Ok(soun) = SounRecord::parse(&header, &subs) {
                                                sounds.insert(header.form_id, soun);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        let skip = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        self.skip(skip)?;
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok(sounds)
    }

    /// 全てのトピック (DIAL) および連動するセリフ (INFO) を一括走査してマップを構築する。
    /// 戻り値: (Topic EDID 大文字 -> (DialRecord, Vec<InfoRecord>), FormID -> InfoRecord)
    pub fn read_all_dialogues_map(
        &mut self,
    ) -> io::Result<(
        HashMap<String, (DialRecord, Vec<InfoRecord>)>,
        HashMap<FormId, InfoRecord>,
    )> {
        let mut topic_map: HashMap<String, (DialRecord, Vec<InfoRecord>)> = HashMap::new();
        let mut info_map: HashMap<FormId, InfoRecord> = HashMap::new();
        let start_pos = 24 + self.header_record.data_size as u64;
        self.reader.seek(SeekFrom::Start(start_pos))?;

        let mut current_dial: Option<DialRecord> = None;
        let mut current_infos: Vec<InfoRecord> = Vec::new();

        while let Some(entry) = self.read_next_entry()? {
            match entry {
                EsmEntry::Group(group) => {
                    if group.target_record_type() == Some(REC_DIAL) {
                        let group_end = self.reader.stream_position()?
                            + (group.group_size as u64 - GroupHeader::SIZE as u64);
                        while self.reader.stream_position()? < group_end {
                            if let Some(inner) = self.read_next_entry()? {
                                match inner {
                                    EsmEntry::Record(rec_hdr, subs) => {
                                        if rec_hdr.type_id == REC_DIAL {
                                            if let Some(dial) = current_dial.take() {
                                                let edid = dial.edid.to_ascii_uppercase();
                                                topic_map.insert(edid, (dial, current_infos));
                                                current_infos = Vec::new();
                                            }
                                            if let Ok(d) = DialRecord::parse(&rec_hdr, &subs) {
                                                current_dial = Some(d);
                                            }
                                        } else if rec_hdr.type_id == REC_INFO {
                                            if let Ok(info) = InfoRecord::parse(&rec_hdr, &subs) {
                                                info_map.insert(info.form_id, info.clone());
                                                current_infos.push(info);
                                            }
                                        }
                                    }
                                    EsmEntry::Group(child_group) => {
                                        // Grp_TopicChild などのサブグループ走査
                                        let sub_size = child_group.group_size as u64
                                            - GroupHeader::SIZE as u64;
                                        let sub_end = self.reader.stream_position()? + sub_size;
                                        while self.reader.stream_position()? < sub_end {
                                            if let Some(inner_entry) = self.read_next_entry()? {
                                                if let EsmEntry::Record(rec_hdr, subs) = inner_entry
                                                {
                                                    if rec_hdr.type_id == REC_INFO {
                                                        if let Ok(info) =
                                                            InfoRecord::parse(&rec_hdr, &subs)
                                                        {
                                                            info_map
                                                                .insert(info.form_id, info.clone());
                                                            current_infos.push(info);
                                                        }
                                                    }
                                                }
                                            } else {
                                                break;
                                            }
                                        }
                                    }
                                }
                            } else {
                                break;
                            }
                        }
                        if let Some(dial) = current_dial.take() {
                            let edid = dial.edid.to_ascii_uppercase();
                            topic_map.insert(edid, (dial, current_infos));
                            current_infos = Vec::new();
                        }
                        continue;
                    }
                    let remaining = group.group_size as u64 - GroupHeader::SIZE as u64;
                    self.skip(remaining)?;
                }
                EsmEntry::Record(rec, _) => {
                    self.skip(rec.data_size as u64)?;
                }
            }
        }

        Ok((topic_map, info_map))
    }
}

