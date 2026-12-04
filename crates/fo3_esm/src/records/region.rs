//! # REGN (リージョン) レコードパーサー (Phase 10b)
//!
//! レイアウトは実データ全数ダンプ (6 ESM, REGN 170 件) で確認し、
//! TES5Edit 由来の fopdoc 定義と突き合わせて確定した。実測根拠:
//! - エリア 259 件 (RPLI + RPLD)。RPLI (端フェード距離) は {0, 512, 1024,
//!   2048} のみ。RPLD は {f32 x, f32 y} の配列 (計 1,993 点)。
//! - RDAT ヘッダ = {type u32, override u8, priority u8, unused u16}。
//!   priority は 50 が既定で {0, 51, 55, 60, 65, 70, 75, 80, 100} を実測
//!   (fopdoc は unused とするが値の分布から priority と確定)。override は 0/1。
//! - type と後続ペイロード (実測): 2→RDOT, 3→RDWT, 4→RDMP, 5→ICON
//!   (土地アイコン。REGN の ICON 3 件は全てこれ), 7→RDSD/RDMD。
//! - RDOT は 52 バイト要素 (全 18 件で割り切れる)。先頭要素の解決先は
//!   STAT TreeDead02 で density 3.0 / parent 0xFFFF (なし) 等が整合。
//! - RDSD は 12 バイト要素 {SOUN, 天候フラグ u32, chance u32}。chance の
//!   最大値はちょうど 10,000,000 (= 100%)、他はパーセント × 100,000 に
//!   float 変換ノイズが乗った値 → chance / 10^7 が確率分率。
//! - RDWT は 12 バイト要素 {WTHR, chance u32, GLOB}。chance は 0 か 100。
//! - RDGS は実データに 0 件だが定義に従いパースする。

use crate::types::FormId;

/// RDAT データ種別: オブジェクト配置。
pub const REGION_DATA_OBJECTS: u32 = 2;
/// RDAT データ種別: 天候。
pub const REGION_DATA_WEATHER: u32 = 3;
/// RDAT データ種別: マップ。
pub const REGION_DATA_MAP: u32 = 4;
/// RDAT データ種別: 土地。
pub const REGION_DATA_LAND: u32 = 5;
/// RDAT データ種別: 草。
pub const REGION_DATA_GRASS: u32 = 6;
/// RDAT データ種別: サウンド。
pub const REGION_DATA_SOUND: u32 = 7;

/// RDSD / WTHR 分類と対応する天候フラグ: 晴れ。
pub const REGION_SOUND_PLEASANT: u32 = 0x01;
/// RDSD 天候フラグ: 曇り。
pub const REGION_SOUND_CLOUDY: u32 = 0x02;
/// RDSD 天候フラグ: 雨。
pub const REGION_SOUND_RAINY: u32 = 0x04;
/// RDSD 天候フラグ: 雪。
pub const REGION_SOUND_SNOWY: u32 = 0x08;

/// RDOT オブジェクトフラグ: 斜面に沿う。
pub const REGION_OBJECT_CONFORM_TO_SLOPE: u8 = 0x01;
/// RDOT オブジェクトフラグ: 木。
pub const REGION_OBJECT_TREE: u8 = 0x40;
/// RDOT オブジェクトフラグ: 巨大岩。
pub const REGION_OBJECT_HUGE_ROCK: u8 = 0x80;

/// リージョンのエリア (ポリゴン)。
#[derive(Clone, Debug, PartialEq)]
pub struct RegionArea {
    /// 端フェード距離 (`RPLI`。0 = ハードエッジ)
    pub edge_falloff: u32,
    /// ポリゴン頂点列 (`RPLD`: ワールド座標 [x, y])
    pub points: Vec<[f32; 2]>,
}

impl RegionArea {
    /// 点 (x, y) がポリゴン内にあるか (偶奇規則レイキャスティング)。
    /// 頂点が 3 未満のエリアは常に false。境界上の点は未定義。
    pub fn contains(&self, x: f32, y: f32) -> bool {
        let pts = &self.points;
        if pts.len() < 3 {
            return false;
        }
        let mut inside = false;
        let mut j = pts.len() - 1;
        for i in 0..pts.len() {
            let (xi, yi) = (pts[i][0], pts[i][1]);
            let (xj, yj) = (pts[j][0], pts[j][1]);
            if (yi > y) != (yj > y) {
                let x_cross = xi + (y - yi) / (yj - yi) * (xj - xi);
                if x < x_cross {
                    inside = !inside;
                }
            }
            j = i;
        }
        inside
    }
}

/// RDOT のオブジェクト配置エントリ (52 バイト)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RegionObject {
    /// 配置物 (TREE / STAT / LTEX) の FormID
    pub object: FormId,
    /// 親エントリの添字 (0xFFFF = なし)
    pub parent_index: u16,
    /// 未使用 2 バイト (生保持)
    pub unused_6: [u8; 2],
    /// 密度
    pub density: f32,
    /// クラスタリング
    pub clustering: u8,
    /// 最小斜度
    pub min_slope: u8,
    /// 最大斜度
    pub max_slope: u8,
    /// フラグ (REGION_OBJECT_*)
    pub flags: u8,
    /// 親に対する半径
    pub radius_with_respect_to_parent: u16,
    /// 半径
    pub radius: u16,
    /// 未解明 4 バイト (生保持)
    pub unknown_20: [u8; 4],
    /// 最大高
    pub max_height: f32,
    /// 沈み込み
    pub sink: f32,
    /// 沈み込み分散
    pub sink_variance: f32,
    /// サイズ分散
    pub size_variance: f32,
    /// 角度分散 [X, Y, Z]
    pub angle_variance: [u16; 3],
    /// 未解明 6 バイト (生保持)
    pub unknown_46: [u8; 6],
}

/// RDSD のサウンドエントリ (12 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionSound {
    /// サウンド (SOUN) の FormID
    pub sound: FormId,
    /// 天候フラグ (REGION_SOUND_*)
    pub flags: u32,
    /// 確率の生値 (10,000,000 = 100%)
    pub chance: u32,
}

impl RegionSound {
    /// 確率分率 (chance / 10^7)。実データの最大値がちょうど 10^7。
    pub fn chance_fraction(&self) -> f64 {
        self.chance as f64 / 10_000_000.0
    }
}

/// RDWT の天候エントリ (12 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionWeather {
    /// 天候 (WTHR) の FormID
    pub weather: FormId,
    /// 確率 (パーセント相当。実データでは 0 か 100)
    pub chance: u32,
    /// 確率を上書きするグローバル変数 (GLOB) の FormID。0 = なし
    pub global: FormId,
}

/// RDGS の草エントリ (8 バイト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct RegionGrass {
    /// 草 (GRAS) の FormID
    pub grass: FormId,
    /// 未解明 4 バイト (生保持)
    pub unknown: [u8; 4],
}

/// RDAT ヘッダで始まるデータエントリ。ペイロードは種別ごとの
/// フィールドに振り分けて保持する (実データでは 1 エントリ 1 種類)。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct RegionDataEntry {
    /// データ種別 (REGION_DATA_*)
    pub data_type: u32,
    /// override フラグ (RDAT バイト 4)
    pub override_flag: bool,
    /// 優先度 (RDAT バイト 5。既定 50)
    pub priority: u8,
    /// オブジェクト配置 (種別 2 の RDOT)
    pub objects: Vec<RegionObject>,
    /// 天候リスト (種別 3 の RDWT)
    pub weathers: Vec<RegionWeather>,
    /// マップ名 (種別 4 の RDMP)
    pub map_name: Option<String>,
    /// 土地アイコン (種別 5 の ICON)
    pub land_icon: Option<String>,
    /// 草リスト (種別 6 の RDGS)
    pub grasses: Vec<RegionGrass>,
    /// サウンドリスト (種別 7 の RDSD)
    pub sounds: Vec<RegionSound>,
    /// 音楽種別 (種別 7 の RDMD: 0 = 既定, 1 = 公共, 2 = ダンジョン)
    pub music_type: Option<u32>,
    /// 音楽 (種別 7 の RDMO: MUSC 参照。実データには出現しない)
    pub music: Option<FormId>,
}

/// リージョンレコード (`REGN`)。
#[derive(Clone, Debug, PartialEq)]
pub struct RegnRecord {
    /// 一意の FormID
    pub form_id: FormId,
    /// エディタ ID (`EDID`)
    pub edid: String,
    /// レコードレベルアイコン (`ICON`、RDAT より前に現れた場合)
    pub icon: Option<String>,
    /// 小アイコン (`MICO`)
    pub mico: Option<String>,
    /// マップ色 (`RCLR`、RGBA)
    pub map_color: [u8; 4],
    /// 所属ワールドスペース (WRLD) の FormID (`WNAM`)
    pub worldspace: Option<FormId>,
    /// エリア列
    pub areas: Vec<RegionArea>,
    /// データエントリ列
    pub data_entries: Vec<RegionDataEntry>,
}

impl RegnRecord {
    /// 点 (x, y) を含む最初のエリアの添字を返す。
    pub fn area_index_at(&self, x: f32, y: f32) -> Option<usize> {
        self.areas.iter().position(|a| a.contains(x, y))
    }

    /// 点 (x, y) がいずれかのエリア内にあるか。
    pub fn contains_point(&self, x: f32, y: f32) -> bool {
        self.area_index_at(x, y).is_some()
    }

    /// 指定種別のデータエントリを出現順に返す。
    pub fn entries_of_type(&self, data_type: u32) -> impl Iterator<Item = &RegionDataEntry> {
        self.data_entries
            .iter()
            .filter(move |e| e.data_type == data_type)
    }

    /// 指定種別で最も優先度の高いエントリを返す (同点は後のものを優先)。
    /// override フラグの意味論: override なエントリは同種別の
    /// 非 override エントリを完全に置き換える (GECK の定義)。
    pub fn winning_entry(&self, data_type: u32) -> Option<&RegionDataEntry> {
        self.entries_of_type(data_type)
            .max_by_key(|e| (e.override_flag, e.priority))
    }
}
