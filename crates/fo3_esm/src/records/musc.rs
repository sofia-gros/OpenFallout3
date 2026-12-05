//! # ミュージックレコード (`MUSC`)
//!
//! ゲーム内音楽の「セット」を定義する。`FNAM` は `Data\Music` 以下の
//! 相対パスで、末尾が `\` の場合はフォルダ指定 (フォルダ内の全トラックを
//! シャッフル再生)、それ以外は単一ファイル指定 (ループまたは特殊キュー)。
//! `FNAM` を持たないレコード (`1NoMusic`) は無音を意味する。
//!
//! 実データ調査 (Phase 11b、全 6 ESM・31 件):
//! - `DefaultExplore` = `explore\`, `DefaultBattle` = `battle\`,
//!   `DefaultDungeon` = `dungeon\`, `DefaultPublic` = `public\`,
//!   `DefaultBase` = `base\`, `TranquilityLaneLP` = `tranquilitylane\`
//!   (いずれもフォルダ指定)
//! - `DefaultDeath` = `special\death.mp3`, `DefaultSuccess` =
//!   `special\success.mp3`, `Endgame01..19`, `Tension`,
//!   `ProjPurityActivate`, `TenpennyLobbyMusic` は単一ファイル指定
//! - セル側の割当は `CELL.XCMO` (616 セルが明示指定、残りは文脈デフォルト)

use crate::header::RecordHeader;
use crate::subrecord::Subrecord;
use crate::types::{FormId, REC_MUSC};
use std::io;

/// `MUSC` の指す再生対象。
#[derive(Clone, Debug, PartialEq)]
pub enum MuscTarget {
    /// `FNAM` 無し: 無音 (`1NoMusic`)
    Silent,
    /// フォルダ指定: フォルダ内の全ファイルをシャッフル再生する
    Folder(String),
    /// 単一ファイル指定
    File(String),
}

/// ミュージックレコード (`MUSC`)。
#[derive(Clone, Debug, PartialEq)]
pub struct MuscRecord {
    /// レコード FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// 再生対象パス (`FNAM`, `Data\Music` 以下・バックスラッシュ区切り)
    pub file_name: Option<String>,
    /// 未対応サブレコード (原文保持)
    pub unknown_subrecords: Vec<Subrecord>,
}

impl MuscRecord {
    /// サブレコード配列から MUSC レコードをパースする。
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        if header.type_id != REC_MUSC {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected MUSC record, found {:?}", header.type_id),
            ));
        }

        let mut edid = String::new();
        let mut file_name = None;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => edid = sub.as_string(),
                b"FNAM" => file_name = Some(sub.as_string()),
                _ => unknown_subrecords.push(sub.clone()),
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            file_name,
            unknown_subrecords,
        })
    }

    /// 再生対象の種別を返す (`FNAM` の形状から決定する)。
    pub fn target(&self) -> MuscTarget {
        match &self.file_name {
            None => MuscTarget::Silent,
            Some(p) if p.ends_with('\\') || p.ends_with('/') => {
                MuscTarget::Folder(p.trim_end_matches(['\\', '/']).to_string())
            }
            Some(p) => MuscTarget::File(p.clone()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::types::FourCC;

    fn header() -> RecordHeader {
        RecordHeader {
            type_id: REC_MUSC,
            data_size: 0,
            flags: 0,
            form_id: FormId(0x00090908),
            vc_info: 0,
            form_version: 15,
            vc_info2: 0,
        }
    }

    fn sub(sig: &[u8; 4], data: &[u8]) -> Subrecord {
        Subrecord {
            type_id: FourCC(*sig),
            data: data.to_vec(),
        }
    }

    #[test]
    fn folder_target() {
        // 実データ: DefaultExplore (0x00090908) EDID + FNAM "explore\"
        let subs = [
            sub(b"EDID", b"DefaultExplore\0"),
            sub(b"FNAM", b"explore\\\0"),
        ];
        let rec = MuscRecord::parse(&header(), &subs).unwrap();
        assert_eq!(rec.edid, "DefaultExplore");
        assert_eq!(rec.target(), MuscTarget::Folder("explore".to_string()));
    }

    #[test]
    fn file_target_and_silent() {
        let subs = [
            sub(b"EDID", b"DefaultDeath\0"),
            sub(b"FNAM", b"special\\death.mp3\0"),
        ];
        let rec = MuscRecord::parse(&header(), &subs).unwrap();
        assert_eq!(
            rec.target(),
            MuscTarget::File("special\\death.mp3".to_string())
        );

        let subs = [sub(b"EDID", b"1NoMusic\0")];
        let rec = MuscRecord::parse(&header(), &subs).unwrap();
        assert_eq!(rec.target(), MuscTarget::Silent);
    }
}
