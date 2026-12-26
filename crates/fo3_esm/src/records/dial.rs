//! # DIAL & INFO (Dialogue & Topic Response) レコードモジュール
//!
//! Fallout 3 の NPC 会話ダイアログトピックおよびセリフ応答レコード。
//!
//! 参照元:
//! - `references/openmw/components/esm4/loaddial.hpp`, `loaddial.cpp`
//! - `references/openmw/components/esm4/loadinfo.hpp`, `loadinfo.cpp`
//! - UESP: `Fallout 3: Mod_File_Format/DIAL`, `Fallout 3: Mod_File_Format/INFO`
//! - Phase 11a 実データ全件調査 (Fallout3.esm 他 5 ESM, 28,607 INFO / 38,023 応答)
//!   および原典バイナリ (`Fallout3.exe` v1.7.0.3) の検証結果。

use crate::header::RecordHeader;
use crate::records::scpt::{ScriptHeader, ScriptLocalVar, ScriptType};
use crate::subrecord::Subrecord;
use crate::types::{FormId, REC_DIAL, REC_INFO};
use std::io;

/// INFO レコードのフラグ定義 (`DATA` 先頭 2 バイト)。
/// 参照元: `references/openmw/components/esm4/loadinfo.hpp:42-54`
pub mod info_flags {
    /// 会話終了フラグ (Goodbye)
    pub const GOODBYE: u16 = 0x0001;
    /// ランダム選択
    pub const RANDOM: u16 = 0x0002;
    /// 一度だけ発言 (SayOnce)
    pub const SAY_ONCE: u16 = 0x0004;
    /// 実データで確認される追加ビット (DATA[0] の bit3)。
    /// 意味は未確定のため名前は付けず生値のまま保持する。
    pub const UNKNOWN_BIT3: u16 = 0x0008;
}

/// 会話ダイアログトピックレコード (`DIAL`)。
///
/// 参照元: `references/openmw/components/esm4/loaddial.hpp:42-65`, `dialogue.hpp:32-44`
#[derive(Clone, Debug, PartialEq)]
pub struct DialRecord {
    /// レコード FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`, 例: "GREETING", "MegatonMoriartyDad")
    pub edid: String,
    /// トピック表示名 / プレイヤー選択肢テキスト (`FULL`)
    pub prompt: Option<String>,
    /// ダイアログ種別 (`DATA[0]`: 実データでは 0=Topic, 1=Conversation, 2=Combat,
    /// 3, 4=Detection, 5, 6=Misc, 7=Radio の 8 値が出現する)
    pub dial_type: u8,
    /// ダイアログフラグ (`DATA[1]`: 0x01=Rumours, 0x02=TopLevel)
    pub dial_flags: u8,
    /// 優先度 (`PNAM`)
    pub priority: f32,
    /// 関連クエスト FormID 群 (`QSTI` / `QSTR`)
    pub quests: Vec<FormId>,
    /// 所属する INFO レコードの FormID 群（パース後に階層付け）
    pub info_ids: Vec<FormId>,
    /// スクリプト FormID (`SCRI`)
    pub script_id: Option<FormId>,
    /// 未知または拡張サブレコード群 (ロスレス保持)
    pub unknown_subrecords: Vec<Subrecord>,
}

impl DialRecord {
    /// プレイヤー選択可能な会話トピックかどうか (DTYP_Topic = 0)
    pub fn is_topic(&self) -> bool {
        self.dial_type == 0
    }

    /// 会話開始時にトップレベル選択肢として表示されるか (0x02: Top-Level)
    pub fn is_top_level(&self) -> bool {
        (self.dial_flags & 0x02) != 0
    }
}

/// 会話・スクリプト条件式 (`CTDA`, 固定 20/24/28 バイト)。
///
/// 参照元: `references/openmw/components/esm4/loadinfo.cpp:81-105`
/// 関数インデックスは原典バイナリの ScriptFunction テーブル (Phase 3 で確定)
/// に従う: 72 = 0x0048 が `GetIsID`。
#[derive(Clone, Debug, PartialEq)]
pub struct TargetCondition {
    /// 比較演算子 (0: ==, 1: !=, 2: >, 3: >=, 4: <, 5: <=, bit 7: OR 結合)
    pub operator: u8,
    /// 比較対象値 (f32)
    pub comparison_value: f32,
    /// 評価関数インデックス (例: 0x0048 = GetIsID)
    pub function_index: u16,
    /// 第1パラメータ (FormID または整数)
    pub param1: u32,
    /// 第2パラメータ
    pub param2: u32,
    /// 実行対象 (0: Subject, 1: Target, 2: Reference)
    pub run_on: u32,
    /// 対象リファレンス FormID
    pub reference: FormId,
}

impl TargetCondition {
    /// バイト列から CTDA 条件式をパースする。
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 20 {
            return None;
        }
        let operator = data[0];
        let comparison_value = f32::from_le_bytes(data[4..8].try_into().ok()?);
        let function_index = u16::from_le_bytes(data[8..10].try_into().ok()?);
        let param1 = u32::from_le_bytes(data[12..16].try_into().ok()?);
        let param2 = if data.len() >= 20 {
            u32::from_le_bytes(data[16..20].try_into().ok()?)
        } else {
            0
        };
        let run_on = if data.len() >= 24 {
            u32::from_le_bytes(data[20..24].try_into().ok()?)
        } else {
            0
        };
        let reference = if data.len() >= 28 {
            FormId(u32::from_le_bytes(data[24..28].try_into().ok()?))
        } else {
            FormId(0)
        };

        Some(Self {
            operator,
            comparison_value,
            function_index,
            param1,
            param2,
            run_on,
            reference,
        })
    }
}

/// 感情タイプ (`TRDT` 内の emotion type)。
/// 参照元: `references/openmw/components/esm4/loadinfo.hpp`
#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum EmotionType {
    #[default]
    Neutral = 0,
    Anger = 1,
    Disgust = 2,
    Fear = 3,
    Sad = 4,
    Happy = 5,
    Surprise = 6,
}

/// セリフ応答メタデータ (`TRDT` サブレコード, 固定 24 バイト)。
///
/// 実データ実測レイアウト (Phase 11a で原典データから確定。旧パーサは
/// response_number を +8、idle を +12 から読んでおり誤りだった):
/// - +0  u32: emotion type
/// - +4  u32: emotion value (0-100)
/// - +8  u32: 未使用 (実データでは 0)
/// - +12 u8:  response number (ボイスファイル接尾辞 `_{INFO}_{n}.ogg` の n)
/// - +13 [u8;3]: 未使用 (実データでは未初期化メモリ由来の 0xCDCDCD 等が入る)
/// - +16 FormID: speaker idle animation (0 = なし)
/// - +20 [u8;4]: 未使用 (同上のゴミ値が入ることがある)
#[derive(Clone, Debug, PartialEq, Default)]
pub struct ResponseData {
    /// 感情タイプ
    pub emotion_type: u32,
    /// 感情強度 (0 - 100)
    pub emotion_value: u32,
    /// レスポンス番号 (1 始まり。ボイス/リップファイルの接尾辞番号)
    pub response_number: u8,
    /// 話者アイドルアニメーション FormID (`IDLE`)
    pub idle_anim: Option<FormId>,
}

impl ResponseData {
    /// `TRDT` バイト列 (24 バイト) からパースする。
    pub fn parse(data: &[u8]) -> Option<Self> {
        if data.len() < 20 {
            return None;
        }
        let emotion_type = u32::from_le_bytes(data[0..4].try_into().ok()?);
        let emotion_value = u32::from_le_bytes(data[4..8].try_into().ok()?);
        let response_number = data[12];
        let idle_raw = u32::from_le_bytes(data[16..20].try_into().ok()?);
        Some(Self {
            emotion_type,
            emotion_value,
            response_number,
            idle_anim: if idle_raw != 0 {
                Some(FormId(idle_raw))
            } else {
                None
            },
        })
    }
}

/// INFO の 1 応答分 (`TRDT` + `NAM1` + `NAM2` + `NAM3` の組)。
///
/// 実データでは 1 INFO に最大で複数応答が連なる (全 ESM で 38,023 応答 /
/// 28,598 INFO)。ボイスファイルは応答ごとに `_{INFO FormID}_{番号}.ogg`
/// (と対応する `.lip`) が存在する。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct InfoResponse {
    /// 応答メタデータ (`TRDT`)
    pub data: ResponseData,
    /// セリフ本文 (`NAM1`)
    pub text: String,
    /// アクター向け演出メモ (`NAM2`)
    pub actor_notes: Option<String>,
    /// 第3テキストスロット (`NAM3`)。実データ 37,030 件中、内容を持つのは
    /// 1 件のみの vestigial なスロットだが、ロスレスに保持する。
    pub nam3: Option<String>,
}

/// INFO に埋め込まれた Result Script ブロック
/// (`SCHR` + `SCDA`/`SCTX`/`SCRO`/`SLSD`/`SCVR`/`SCRV`)。
///
/// INFO は `NEXT` マーカーを境に最大 2 ブロックを持つ (Phase 11a 実測:
/// 1 ブロック目のみコードあり 953 件 / 2 ブロック目のみ 4,089 件 / 両方 178 件)。
/// 位置により `begin_script` (NEXT より前) と `end_script` (NEXT より後) に
/// 分けて保持する。
#[derive(Clone, Debug, PartialEq, Default)]
pub struct DialogueScript {
    /// スクリプトヘッダ (`SCHR`)
    pub header: Option<ScriptHeader>,
    /// コンパイル済みバイトコード (`SCDA`)
    pub bytecode: Vec<u8>,
    /// ソーステキスト (`SCTX`)
    pub source: Option<String>,
    /// 参照オブジェクト群 (`SCRO` / `SCRV`)
    pub ref_objects: Vec<FormId>,
    /// 参照一覧の SCRV 要素の変数インデックス (SCRO は None)。
    /// ScptRecord::ref_vars と同じ規約 (F-24)。
    pub ref_vars: Vec<Option<u16>>,
    /// ローカル変数定義 (`SLSD` + `SCVR`)
    pub local_vars: Vec<ScriptLocalVar>,
    /// 上記で解釈しなかったブロック内サブレコード (ロスレス保持)
    pub extra_subrecords: Vec<Subrecord>,
}

/// DialogueScript の構築用ワーク領域。
#[derive(Default)]
struct DialogueScriptBuilder {
    script: DialogueScript,
    pending_slsd: Option<(u32, u32)>,
    /// ブロック内サブレコードの生保持 (3 ブロック目以降の溢れ対策)
    raw: Vec<Subrecord>,
}

impl DialogueScriptBuilder {
    fn absorb(&mut self, sub: &Subrecord) {
        self.raw.push(sub.clone());
        match &sub.type_id.0 {
            b"SCHR" => {
                if sub.data.len() >= 20 {
                    let d = &sub.data;
                    let rd32 = |o: usize| u32::from_le_bytes(d[o..o + 4].try_into().unwrap());
                    let rd16 = |o: usize| u16::from_le_bytes(d[o..o + 2].try_into().unwrap());
                    self.script.header = Some(ScriptHeader {
                        ref_count: rd32(4),
                        compiled_size: rd32(8),
                        variable_count: rd32(12),
                        script_type: ScriptType::from(rd16(16)),
                        flags: rd16(18),
                    });
                }
            }
            b"SCDA" => {
                self.script.bytecode = sub.data.clone();
            }
            b"SCTX" => {
                self.script.source = Some(sub.as_string());
            }
            b"SCRO" | b"SCRV" => {
                if sub.data.len() >= 4 {
                    let id = u32::from_le_bytes(sub.data[..4].try_into().unwrap());
                    self.script.ref_objects.push(FormId(id));
                    self.script
                        .ref_vars
                        .push(if &sub.type_id.0 == b"SCRV" {
                            Some(id as u16)
                        } else {
                            None
                        });
                }
            }
            b"SLSD" => {
                if sub.data.len() >= 20 {
                    let d = &sub.data;
                    let index = u32::from_le_bytes(d[0..4].try_into().unwrap());
                    let var_type = u32::from_le_bytes(d[16..20].try_into().unwrap());
                    self.pending_slsd = Some((index, var_type));
                } else if sub.data.len() >= 4 {
                    let index = u32::from_le_bytes(sub.data[..4].try_into().unwrap());
                    self.pending_slsd = Some((index, 0));
                }
            }
            b"SCVR" => {
                if let Some((index, var_type)) = self.pending_slsd.take() {
                    self.script.local_vars.push(ScriptLocalVar {
                        index,
                        var_type,
                        name: sub.as_string(),
                    });
                } else {
                    self.script.extra_subrecords.push(sub.clone());
                }
            }
            _ => {
                self.script.extra_subrecords.push(sub.clone());
            }
        }
    }
}

/// トピックへの応答セリフレコード (`INFO`)。
///
/// 参照元: `references/openmw/components/esm4/loadinfo.hpp:56-85`, `loadinfo.cpp:51-185`
/// および Phase 11a の実データ全件調査。
#[derive(Clone, Debug, PartialEq)]
pub struct InfoRecord {
    /// レコード FormID
    pub form_id: FormId,
    /// 親 DIAL (Topic) FormID (`PNAM` または所属グループ)
    pub topic_id: Option<FormId>,
    /// 応答リスト (`TRDT`+`NAM1`+`NAM2`+`NAM3` の繰り返し)。
    /// 実データでは 1 INFO に複数応答が連なることがある。
    pub responses: Vec<InfoResponse>,
    /// NPC 応答セリフ本文 (`NAM1`, 先頭応答の互換ビュー)
    pub response_text: String,
    /// アクター向け演出メモ (`NAM2`, 先頭応答の互換ビュー)
    pub actor_notes: Option<String>,
    /// フラグ (`DATA[0..2]`: 0x01=Goodbye, 0x02=Random, 0x04=Say Once)
    pub flags: u16,
    /// `DATA` 4 バイトの生値。byte1 は 199 件のみ 1、byte2 は DNAM 保有
    /// INFO で 0x80 台が多く、byte3 は 0/1/2。意味未確定のため生保持する。
    pub data_raw: [u8; 4],
    /// 所属クエスト FormID (`QSTI`、全 INFO に存在)
    pub quest_id: Option<FormId>,
    /// 話者 NPC の FormID (`ANAM` または `CTDA: GetIsID`)
    pub speaker_npc: Option<FormId>,
    /// 評価条件式リスト (`CTDA`)
    pub conditions: Vec<TargetCondition>,
    /// レスポンスメタデータ (`TRDT`, 先頭応答の互換ビュー)
    pub response_data: Option<ResponseData>,
    /// スピーチチャレンジ難易度 (`DNAM`: 0=なし/最低 〜 5 段階。
    /// GMST `iSpeechChallengeDifficulty*` のスキル閾値に対応)
    pub speech_challenge: Option<u32>,
    /// チャレンジ/ゲート対象 (`KNAM`: `AVIF` = チェックするスキル、
    /// `PERK` = 所持必須パーク)
    pub check_ref: Option<FormId>,
    /// プロンプト置換テキスト (`RNAM`)
    pub prompt_override: Option<String>,
    /// 分岐先選択肢トピック FormID 群 (`TCLT` / `NAME`)
    pub choices: Vec<FormId>,
    /// 強制/失敗時リンク先トピック FormID 群 (`TCLF`)。
    /// 実データでは失敗セリフが TCLF で GREETING 系トピックへ戻す等に使う。
    pub forced_choices: Vec<FormId>,
    /// 発言時にプレイヤーが習得するトピック (`TPIC`: DIAL 参照)
    pub added_topic: Option<FormId>,
    /// 話者アイドルアニメーション (`SNAM`: IDLE 参照)
    pub speaker_idle: Option<FormId>,
    /// 聞き手アイドルアニメーション (`LNAM`: IDLE 参照)
    pub listener_idle: Option<FormId>,
    /// 音声オーバーライド (`SNDD`: SOUN 参照、全データで 1 件のみ)
    pub sound_override: Option<FormId>,
    /// 発言開始時スクリプト (`NEXT` より前の埋め込みスクリプトブロック)
    pub begin_script: Option<DialogueScript>,
    /// 発言終了時スクリプト (`NEXT` より後の埋め込みスクリプトブロック)
    pub end_script: Option<DialogueScript>,
    /// 選択時 Result Script ソース文字列 (互換ビュー: end → begin の順で解決)
    pub result_script_source: Option<String>,
    /// 選択時 Result Script バイトコード (互換ビュー: end → begin の順で解決)
    pub result_script_bytecode: Option<Vec<u8>>,
    /// 未知または拡張サブレコード群 (ロスレス保持)
    pub unknown_subrecords: Vec<Subrecord>,
}

impl DialRecord {
    /// サブレコード群から DIAL レコードをパースする。
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        if header.type_id != REC_DIAL {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected DIAL record, found {:?}", header.type_id),
            ));
        }

        let mut edid = String::new();
        let mut prompt = None;
        let mut quests = Vec::new();
        let mut dial_type = 0u8;
        let mut dial_flags = 0u8;
        let mut priority = 0.0f32;
        let mut script_id = None;
        let mut unknown_subrecords = Vec::new();

        for sub in subrecords {
            match &sub.type_id.0 {
                b"EDID" => {
                    edid = sub.as_string();
                }
                b"FULL" => {
                    let s = sub.as_string();
                    if !s.is_empty() {
                        prompt = Some(s);
                    }
                }
                b"DATA" => {
                    if !sub.data.is_empty() {
                        dial_type = sub.data[0];
                    }
                    if sub.data.len() >= 2 {
                        dial_flags = sub.data[1];
                    }
                }
                b"PNAM" => {
                    if sub.data.len() >= 4 {
                        priority = f32::from_le_bytes(sub.data[..4].try_into().unwrap());
                    }
                }
                b"QSTI" | b"QSTR" => {
                    if sub.data.len() >= 4 {
                        let id = u32::from_le_bytes(sub.data[..4].try_into().unwrap());
                        quests.push(FormId(id));
                    }
                }
                b"SCRI" => {
                    if sub.data.len() >= 4 {
                        let id = u32::from_le_bytes(sub.data[..4].try_into().unwrap());
                        script_id = Some(FormId(id));
                    }
                }
                _ => {
                    unknown_subrecords.push(sub.clone());
                }
            }
        }

        Ok(Self {
            form_id: header.form_id,
            edid,
            prompt,
            dial_type,
            dial_flags,
            priority,
            quests,
            info_ids: Vec::new(),
            script_id,
            unknown_subrecords,
        })
    }
}

impl InfoRecord {
    /// サブレコード群から INFO レコードをパースする。
    pub fn parse(header: &RecordHeader, subrecords: &[Subrecord]) -> io::Result<Self> {
        if header.type_id != REC_INFO {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                format!("Expected INFO record, found {:?}", header.type_id),
            ));
        }

        let mut topic_id = None;
        let mut flags = 0u16;
        let mut data_raw = [0u8; 4];
        let mut quest_id = None;
        let mut speaker_npc = None;
        let mut conditions = Vec::new();
        let mut speech_challenge = None;
        let mut check_ref = None;
        let mut prompt_override = None;
        let mut choices = Vec::new();
        let mut forced_choices = Vec::new();
        let mut added_topic = None;
        let mut speaker_idle = None;
        let mut listener_idle = None;
        let mut sound_override = None;
        let mut unknown_subrecords = Vec::new();

        // 応答リストの構築 (TRDT が新しい応答を開始する)
        let mut responses: Vec<InfoResponse> = Vec::new();
        let mut cur_response: Option<InfoResponse> = None;
        let mut finish_response = |cur: &mut Option<InfoResponse>, list: &mut Vec<InfoResponse>| {
            if let Some(r) = cur.take() {
                list.push(r);
            }
        };

        // 埋め込みスクリプトブロックの構築 (SCHR が新しいブロックを開始する)
        let mut script_blocks: Vec<DialogueScriptBuilder> = Vec::new();
        let mut cur_script: Option<DialogueScriptBuilder> = None;
        // NEXT が出現した時点で確定していたブロック数 (= begin 側ブロック数)
        let mut begin_block_count: Option<usize> = None;

        let form_id_of = |sub: &Subrecord| -> Option<FormId> {
            if sub.data.len() >= 4 {
                let id = u32::from_le_bytes(sub.data[..4].try_into().unwrap());
                if id != 0 {
                    return Some(FormId(id));
                }
            }
            None
        };

        for sub in subrecords {
            match &sub.type_id.0 {
                b"DATA" => {
                    // 原典 TopicInfoData (`decomp/include/TopicInfoData.h:7-11`):
                    // byte0 = type, byte1 = nextSpeaker, byte2 = flags, byte3 = DialogueMetadata。
                    // 旧実装は先頭 2 バイト (type+nextSpeaker) を flags として誤読していた (04-esm B-1)。
                    for (i, b) in sub.data.iter().take(4).enumerate() {
                        data_raw[i] = *b;
                    }
                    if sub.data.len() >= 3 {
                        flags = sub.data[2] as u16;
                    }
                }
                b"QSTI" => {
                    quest_id = form_id_of(sub);
                }
                b"TRDT" => {
                    finish_response(&mut cur_response, &mut responses);
                    let mut r = InfoResponse::default();
                    if let Some(d) = ResponseData::parse(&sub.data) {
                        r.data = d;
                    }
                    cur_response = Some(r);
                }
                b"NAM1" => {
                    let r = cur_response.get_or_insert_with(InfoResponse::default);
                    r.text = sub.as_string();
                }
                b"NAM2" => {
                    let s = sub.as_string();
                    if !s.is_empty() {
                        let r = cur_response.get_or_insert_with(InfoResponse::default);
                        r.actor_notes = Some(s);
                    }
                }
                b"NAM3" => {
                    let s = sub.as_string();
                    let r = cur_response.get_or_insert_with(InfoResponse::default);
                    r.nam3 = if s.is_empty() { None } else { Some(s) };
                }
                b"ANAM" => {
                    if speaker_npc.is_none() {
                        speaker_npc = form_id_of(sub);
                    }
                }
                b"DNAM" => {
                    if sub.data.len() >= 4 {
                        speech_challenge =
                            Some(u32::from_le_bytes(sub.data[..4].try_into().unwrap()));
                    }
                }
                b"KNAM" => {
                    check_ref = form_id_of(sub);
                }
                b"RNAM" => {
                    let s = sub.as_string();
                    if !s.is_empty() {
                        prompt_override = Some(s);
                    }
                }
                b"PNAM" => {
                    topic_id = form_id_of(sub);
                }
                b"TCLT" | b"NAME" => {
                    if let Some(id) = form_id_of(sub) {
                        choices.push(id);
                    }
                }
                b"TCLF" => {
                    if let Some(id) = form_id_of(sub) {
                        forced_choices.push(id);
                    }
                }
                b"TPIC" => {
                    added_topic = form_id_of(sub);
                }
                b"SNAM" => {
                    speaker_idle = form_id_of(sub);
                }
                b"LNAM" => {
                    listener_idle = form_id_of(sub);
                }
                b"SNDD" => {
                    sound_override = form_id_of(sub);
                }
                b"CTDA" => {
                    if let Some(cond) = TargetCondition::parse(&sub.data) {
                        // 参照元: `references/openmw/components/esm4/script.hpp:114` (FUN_GetIsID = 72 = 0x0048)
                        if cond.function_index == 0x0048
                            && speaker_npc.is_none()
                            && cond.param1 != 0
                        {
                            speaker_npc = Some(FormId(cond.param1));
                        }
                        conditions.push(cond);
                    }
                }
                b"SCHR" => {
                    if let Some(b) = cur_script.take() {
                        script_blocks.push(b);
                    }
                    let mut b = DialogueScriptBuilder::default();
                    b.absorb(sub);
                    cur_script = Some(b);
                }
                b"SCDA" | b"SCTX" | b"SCRO" | b"SCRV" | b"SLSD" | b"SCVR" => {
                    match cur_script.as_mut() {
                        Some(b) => b.absorb(sub),
                        None => unknown_subrecords.push(sub.clone()),
                    }
                }
                b"NEXT" => {
                    if begin_block_count.is_none() {
                        begin_block_count =
                            Some(script_blocks.len() + usize::from(cur_script.is_some()));
                    }
                }
                _ => {
                    unknown_subrecords.push(sub.clone());
                }
            }
        }
        finish_response(&mut cur_response, &mut responses);
        if let Some(b) = cur_script.take() {
            script_blocks.push(b);
        }

        // ブロックの begin / end 振り分け。NEXT が無い場合は単一ブロックを
        // begin とし、2 ブロック目以降の溢れは生サブレコードとして保持する。
        let split = begin_block_count.unwrap_or(1).min(script_blocks.len());
        let mut blocks_iter = script_blocks.into_iter();
        let begin_script = if split >= 1 {
            blocks_iter.next().map(|b| b.script)
        } else {
            None
        };
        let mut end_script = None;
        for b in blocks_iter {
            if end_script.is_none() {
                end_script = Some(b.script);
            } else {
                // 想定外の 3 ブロック目以降: 生のまま保持 (ロスレス)
                unknown_subrecords.extend(b.raw);
            }
        }

        let first = responses.first();
        let response_text = first.map(|r| r.text.clone()).unwrap_or_default();
        let actor_notes = first.and_then(|r| r.actor_notes.clone());
        let response_data = first.map(|r| r.data.clone());
        let result_script_source = end_script
            .as_ref()
            .and_then(|s| s.source.clone())
            .or_else(|| begin_script.as_ref().and_then(|s| s.source.clone()));
        let result_script_bytecode = end_script
            .as_ref()
            .map(|s| s.bytecode.clone())
            .filter(|b| !b.is_empty())
            .or_else(|| begin_script.as_ref().map(|s| s.bytecode.clone()));

        Ok(Self {
            form_id: header.form_id,
            topic_id,
            responses,
            response_text,
            actor_notes,
            flags,
            data_raw,
            quest_id,
            speaker_npc,
            conditions,
            response_data,
            speech_challenge,
            check_ref,
            prompt_override,
            choices,
            forced_choices,
            added_topic,
            speaker_idle,
            listener_idle,
            sound_override,
            begin_script,
            end_script,
            result_script_source,
            result_script_bytecode,
            unknown_subrecords,
        })
    }

    /// 会話終了 (Goodbye) フラグが立っているかを返す。
    pub fn is_goodbye(&self) -> bool {
        (self.flags & info_flags::GOODBYE) != 0
    }

    /// 一度だけ発言 (SayOnce) フラグが立っているかを返す。
    pub fn is_say_once(&self) -> bool {
        (self.flags & info_flags::SAY_ONCE) != 0
    }

    /// ランダム選択 (Random) フラグが立っているかを返す。
    pub fn is_random(&self) -> bool {
        (self.flags & info_flags::RANDOM) != 0
    }

    /// スピーチチャレンジ対象 INFO か (DNAM が存在し 0 でない)。
    pub fn is_speech_challenge(&self) -> bool {
        matches!(self.speech_challenge, Some(d) if d != 0)
    }
}
