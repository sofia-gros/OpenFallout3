//! ロード画面 (LSCR) レコードの収集と選択。
//!
//! 出荷マスターの LSCR レコードがロード画面の素材の正本である
//! (2026-12-17 実測センサス: Fallout3.esm 単体で 150 件、全件が
//! EDID / ICON / DESC を持ち、223 件の LNAM が付くものがある):
//! - `ICON`: 全面アートの DDS パス (例 `Interface\Loading\loading_metro02.dds`)。
//!   `menus/loading_menu.xml` の `loading_world_image` (id 12) は
//!   ファイル名を持たず、コード側がこの値を供給する。
//! - `DESC`: ロード画面に表示される豆知識テキスト (100〜140 字程度)。
//!   表示先タイルの同定は `loading_presenter` 側のコメント参照。
//! - `LNAM`: 場所条件 (12 バイト = FormID + 8 バイト)。対象の
//!   セル／ワールドスペースを指すものが場所固有画面になる。
//!   残り 8 バイト (グリッド座標とみられる) の解釈は未確定の
//!   ためシームとして FormID 一致のみで照合する。
//!
//! 収集は `fo3_esm::EsmReader` のヘッダー走査 + 対象レコードのみ
//! 本体読みで行う (Step 15 の走査方式と同じ)。選択規則は
//! 場所一致を優先し、無ければ LNAM を持たない一般画面を回転
//! させる。原典の選択は InterfaceManager 側 (逆コンパイル未再構成)
//! のため、回転方式はシームとして明示する。

use std::path::Path;

use fo3_esm::types::{FourCC, SUB_EDID, SUB_ICON, SUB_LNAM};
use fo3_esm::{EsmEntryHeader, EsmReader, LoadOrder};

const REC_LSCR: FourCC = FourCC(*b"LSCR");
const SUB_DESC: FourCC = FourCC(*b"DESC");

/// 1 件のロード画面 (LSCR レコードの表示用フィールド)。
#[derive(Clone, Debug, PartialEq)]
pub struct LoadScreen {
    /// 全体空間 FormID。
    pub form_id: u32,
    /// エディタ ID (例 `GeneralLoadScreen08`)。
    pub edid: String,
    /// 全面アートの DDS パス (ICON、そのままの表記)。
    pub image: String,
    /// 豆知識テキスト (DESC)。
    pub text: String,
    /// 場所条件の FormID 群 (LNAM 先頭 4 バイト、全体空間化済み)。
    pub locations: Vec<u32>,
}

impl LoadScreen {
    /// 場所固有画面かどうか (LNAM を 1 件でも持つ)。
    pub fn is_location_specific(&self) -> bool {
        !self.locations.is_empty()
    }
}

/// ロードオーダーの全プラグインから LSCR を収集する。
/// 開けないプラグインは読み飛ばす (マスター解析側が別途失敗を
/// 報告する経路のため、ここでは握りつぶさず件数だけ返す)。
pub fn collect_load_screens(data_dir: &str) -> Vec<LoadScreen> {
    let order = match LoadOrder::discover(Path::new(data_dir)) {
        Ok(o) => o,
        Err(e) => {
            eprintln!("[LoadScreen] ロードオーダー探索に失敗: {e}");
            return Vec::new();
        }
    };
    let mut out = Vec::new();
    for (index, plugin) in order.plugins().iter().enumerate() {
        let mut reader = match EsmReader::open(&plugin.path) {
            Ok(r) => r,
            Err(e) => {
                eprintln!("[LoadScreen] {} を開けません: {e}", plugin.file_name);
                continue;
            }
        };
        loop {
            let header = match reader.read_next_entry_header() {
                Ok(Some(h)) => h,
                Ok(None) => break,
                Err(_) => break,
            };
            let record = match header {
                EsmEntryHeader::Record(r) => r,
                EsmEntryHeader::Group(_) => continue,
            };
            if record.type_id != REC_LSCR {
                if reader.skip_record_data(&record).is_err() {
                    break;
                }
                continue;
            }
            let subs = match reader.read_record_data(&record) {
                Ok(s) => s,
                Err(_) => break,
            };
            let mut screen = LoadScreen {
                form_id: order
                    .globalize(index, fo3_esm::FormId(record.form_id.0))
                    .map(|f| f.0)
                    .unwrap_or(record.form_id.0),
                edid: String::new(),
                image: String::new(),
                text: String::new(),
                locations: Vec::new(),
            };
            for sub in &subs {
                match sub.type_id {
                    t if t == SUB_EDID => screen.edid = sub.as_string(),
                    t if t == SUB_ICON => screen.image = sub.as_string(),
                    t if t == SUB_DESC => screen.text = sub.as_string(),
                    t if t == SUB_LNAM => {
                        if sub.data.len() >= 4 {
                            let local = u32::from_le_bytes([
                                sub.data[0],
                                sub.data[1],
                                sub.data[2],
                                sub.data[3],
                            ]);
                            let global = order
                                .globalize(index, fo3_esm::FormId(local))
                                .map(|f| f.0)
                                .unwrap_or(local);
                            screen.locations.push(global);
                        }
                    }
                    _ => {}
                }
            }
            // アートもテキストも無いレコードは表示に使えない。
            if !screen.image.is_empty() && !screen.text.is_empty() {
                out.push(screen);
            }
        }
    }
    println!("[LoadScreen] LSCR を {} 件収集しました", out.len());
    out
}

/// 表示するロード画面を選ぶ。`dest_form_id` (遷移先セル等の
/// 全体空間 FormID) に LNAM が一致する場所固有画面を優先し、
/// 無ければ一般画面 (LNAM 無し) を `rotation` で回転させる。
/// 候補が全く無い場合は None。
pub fn pick_load_screen(
    screens: &[LoadScreen],
    dest_form_id: Option<u32>,
    rotation: usize,
) -> Option<&LoadScreen> {
    if screens.is_empty() {
        return None;
    }
    if let Some(dest) = dest_form_id {
        let specific: Vec<&LoadScreen> = screens
            .iter()
            .filter(|s| s.locations.contains(&dest))
            .collect();
        if !specific.is_empty() {
            return Some(specific[rotation % specific.len()]);
        }
    }
    let general: Vec<&LoadScreen> = screens
        .iter()
        .filter(|s| !s.is_location_specific())
        .collect();
    if !general.is_empty() {
        return Some(general[rotation % general.len()]);
    }
    Some(&screens[rotation % screens.len()])
}
