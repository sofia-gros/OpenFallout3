//! B023 ドラフト: 真偽タイムライン補間器 (時刻評価・生成・複製) 。
//!
//! 各関数は原典の計算トレースをそのまま写す。キー補間など
//! 未モデル化の被呼び出しは継ぎ目 (クロージャ引数) とする。

use super::b023_bool_anim::BOOL_CACHE_INVALID;

/// 真偽タイムライン補間器の状態。
#[derive(Debug, Clone, PartialEq)]
pub struct BoolTimelineState {
    /// 前回評価時刻。
    pub last_time: f32,
    /// キャッシュ値 (無効マーカーあり)。
    pub cached: u8,
    /// 前回値。
    pub previous_value: u8,
    /// 現在のキー索引。
    pub index: u32,
    /// キーデータの有無と内容。
    pub data: Option<BoolKeyData>,
}

/// 真偽キーデータ。
#[derive(Debug, Clone, PartialEq)]
pub struct BoolKeyData {
    /// キー種別。
    pub key_type: u32,
    /// 要素間隔 (バイト)。
    pub stride: usize,
    /// キー列 (各要素先頭バイトが反対値)。
    pub keys: Vec<u8>,
    /// キー個数。
    pub count: u32,
}

impl BoolTimelineState {
    /// 時刻での真偽評価。原典トレースの分岐と走査順をそのまま写す。
    pub fn evaluate<Interpolate>(
        &mut self,
        time: f32,
        out: &mut bool,
        mut interpolate: Interpolate,
    ) -> bool
    where
        Interpolate: FnMut(f32, &BoolKeyData, &mut u32) -> u8,
    {
        if self.last_time == time {
            if self.cached == BOOL_CACHE_INVALID {
                *out = false;
                return false;
            }
            *out = self.cached != 0;
            return true;
        }
        if let Some(data) = self.data.clone() {
            let previous_index = self.index;
            let opposite = interpolate(time, &data, &mut self.index);
            let current = self.index;
            let mut result = opposite;
            if opposite == self.previous_value {
                let value = if opposite == 0 { 1 } else { 0 };
                let mut found = false;
                if previous_index != current && previous_index + 1 > current {
                    let mut ui = previous_index + 1;
                    while ui < data.count {
                        if data.keys[data.stride * ui as usize] == value {
                            found = true;
                            break;
                        }
                        ui += 1;
                    }
                    if !found && opposite != value {
                        let mut ui2 = 0;
                        while ui2 < current {
                            if data.keys[data.stride * ui2 as usize] == value {
                                found = true;
                                break;
                            }
                            ui2 += 1;
                        }
                    }
                } else {
                    let mut ui3 = previous_index + 1;
                    while ui3 < current && ui3 < data.count {
                        if data.keys[data.stride * ui3 as usize] == value {
                            found = true;
                            break;
                        }
                        ui3 += 1;
                    }
                }
                if found {
                    result = value;
                }
            }
            self.cached = if result != 0 { 1 } else { 0 };
            self.previous_value = opposite;
        }
        if self.cached == BOOL_CACHE_INVALID {
            *out = false;
            return false;
        }
        *out = self.cached != 0;
        self.last_time = time;
        true
    }
}

/// 真偽補間器の生成状態 (リンク済み)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct BoolInterpolatorObject {
    /// 表タグ。
    pub table_tag: u32,
    /// 前回索引 (初期値 0)。
    pub last_index: u32,
    /// 真偽値 (初期値 0)。
    pub bool_value: u8,
    /// リンク済みかどうか。
    pub linked: bool,
}

/// 真偽補間器の表タグ。
pub const BOOL_INTERP_TABLE_TAG: u32 = 1;

/// データ付き構築: リンク処理を行い、索引と値を 0 にする。
pub fn construct_bool_interpolator(linked: bool) -> BoolInterpolatorObject {
    BoolInterpolatorObject {
        table_tag: BOOL_INTERP_TABLE_TAG,
        last_index: 0,
        bool_value: 0,
        linked,
    }
}

/// 生成: 0x20 バイト確保→リンク (引数なし) →表タグと 2 フィールド
/// を初期化。確保失敗なら無を返す。
pub fn create_bool_interpolator<Alloc>(mut alloc: Alloc) -> Option<BoolInterpolatorObject>
where
    Alloc: FnMut(usize) -> Option<BoolInterpolatorObject>,
{
    let mut object = alloc(0x20)?;
    object.linked = true;
    object.table_tag = BOOL_INTERP_TABLE_TAG;
    object.last_index = 0;
    object.bool_value = 0;
    Some(object)
}

/// 複製: 新規構築した複写先へ複写継ぎ目を適用して返す。
pub fn clone_bool_interpolator<CloneTo>(mut clone_to: CloneTo) -> BoolInterpolatorObject
where
    CloneTo: FnMut(&mut BoolInterpolatorObject),
{
    let mut dest = construct_bool_interpolator(false);
    clone_to(&mut dest);
    dest
}

/// キー基底補間器の生成状態。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct KeyBasedInterpolatorObject {
    /// 表タグ。
    pub table_tag: u32,
    /// キャッシュ (初期値は無効マーカー)。
    pub cached: u8,
    /// 第 1 フィールド (初期値 0)。
    pub field10: u32,
    /// 第 2 フィールド (初期値 0)。
    pub field14: u32,
}

/// キー基底補間器の表タグ。
pub const KEY_BASED_TABLE_TAG: u32 = 2;

/// キー基底補間器の生成: 0x18 バイト確保→構築→表タグ・キャッシュ
/// 初期値・2 フィールド 0 を設定。確保失敗なら無を返す。
pub fn create_key_based_interpolator<Alloc>(mut alloc: Alloc) -> Option<KeyBasedInterpolatorObject>
where
    Alloc: FnMut(usize) -> Option<KeyBasedInterpolatorObject>,
{
    let mut object = alloc(0x18)?;
    object.table_tag = KEY_BASED_TABLE_TAG;
    object.cached = BOOL_CACHE_INVALID;
    object.field10 = 0;
    object.field14 = 0;
    Some(object)
}

/// 変換付き複写の状態。
#[derive(Debug, Clone, PartialEq)]
pub struct TransformCloneState {
    /// フラグ。
    pub flag: bool,
    /// 変換データ (タグ)。
    pub transform_data: Option<u32>,
    /// 現在値。
    pub current_value: u32,
}

impl TransformCloneState {
    /// 複写: 基底複写の継ぎ目→フラグ→変換データ→現在値の順に写す。
    pub fn clone_to<BaseCopy>(&self, dest: &mut Self, mut base_copy: BaseCopy)
    where
        BaseCopy: FnMut(&Self, &mut Self),
    {
        base_copy(self, dest);
        dest.flag = self.flag;
        dest.transform_data = self.transform_data;
        dest.current_value = self.current_value;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn timeline_evaluate() {
        let data = BoolKeyData {
            key_type: 0,
            stride: 1,
            keys: vec![0, 1, 0],
            count: 3,
        };
        let mut state = BoolTimelineState {
            last_time: -1.0,
            cached: BOOL_CACHE_INVALID,
            previous_value: 0,
            index: 0,
            data: Some(data),
        };
        let mut out = false;
        // interpolate は索引を 2 へ進め 0 を返す。前回値と同値なので
        // 反対値 1 を前方走査し、索引 1 に見つけて結果が 1 になる。
        let ok = state.evaluate(1.0, &mut out, |_, _, index| {
            *index = 2;
            0
        });
        assert!(ok);
        assert!(out);
        assert_eq!(state.cached, 1);
        // 同時刻はキャッシュから返す。
        let ok2 = state.evaluate(1.0, &mut out, |_, _, _| panic!("cached"));
        assert!(ok2 && out);
        // データなし・キャッシュ無効なら偽。
        let mut empty = BoolTimelineState {
            last_time: -1.0,
            cached: BOOL_CACHE_INVALID,
            previous_value: 0,
            index: 0,
            data: None,
        };
        assert!(!empty.evaluate(0.5, &mut out, |_, _, _| 0));
        assert!(!out);
    }

    #[test]
    fn create_objects() {
        let made = create_bool_interpolator(|size| {
            assert_eq!(size, 0x20);
            Some(BoolInterpolatorObject {
                table_tag: 0,
                last_index: 9,
                bool_value: 9,
                linked: false,
            })
        });
        assert_eq!(
            made,
            Some(BoolInterpolatorObject {
                table_tag: BOOL_INTERP_TABLE_TAG,
                last_index: 0,
                bool_value: 0,
                linked: true
            })
        );
        assert_eq!(create_bool_interpolator(|_| None), None);
        let key_based = create_key_based_interpolator(|size| {
            assert_eq!(size, 0x18);
            Some(KeyBasedInterpolatorObject {
                table_tag: 0,
                cached: 0,
                field10: 9,
                field14: 9,
            })
        });
        assert_eq!(key_based.unwrap().cached, BOOL_CACHE_INVALID);
        let cloned = clone_bool_interpolator(|dest| dest.bool_value = 1);
        assert_eq!(cloned.bool_value, 1);
        let source = TransformCloneState {
            flag: true,
            transform_data: Some(3),
            current_value: 8,
        };
        let mut dest = TransformCloneState {
            flag: false,
            transform_data: None,
            current_value: 0,
        };
        source.clone_to(&mut dest, |_, _| {});
        assert_eq!(dest, source);
    }
}
