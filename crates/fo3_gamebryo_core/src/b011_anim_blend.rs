//! B011 ドラフト: ブレンド変換補間の本体とシーケンス配列操作。
//!
//! 根拠はステップ1監査台帳の要素トレース。補間器や要素の実体は
//! トレイトとして受け取り、意味を発明しない。

use super::b011_anim_controllers::QuatValue;
use super::b011_anim_keys::INVALID_TIME;

/// 変換値 (平行移動・回転・スケール)。各成分は無効マーカーを取りうる。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct TransformValue {
    /// 平行移動
    pub translate: [f32; 3],
    /// 回転 (x,y,z,w)
    pub rotate: QuatValue,
    /// スケール
    pub scale: f32,
}

/// ブレンド項目。時刻取得と補間更新は項目側の責務として受ける。
pub trait BlendItem {
    /// 正規化済み重み
    fn normalized_weight(&self) -> f32;
    /// 補間器が存在するか
    fn has_interpolator(&self) -> bool;
    /// 時刻取得。失敗時は false。
    fn get_time(&mut self, out_time: &mut f32) -> bool;
    /// 補間更新。成功時 Some、失敗時 None。
    fn update(&mut self, time: f32) -> Option<TransformValue>;
}

/// 成分の四捨五入積 (原典の RoundedProduct: 積を最も近い整数へ丸めた値)。
fn rounded_product(a: f32, b: f32) -> f32 {
    (a * b).round()
}

/// 複数項目ブレンドの本体 (台帳 G060:177)。
/// 重み付きで平行移動・回転・スケールを蓄積し、最後に重みで割って正規化する。
/// 3成分すべてが無効マーカーのままなら false を返す。
pub fn blend_transform_update<I: BlendItem>(
    items: &mut [I],
    update_time: f32,
    result: &mut TransformValue,
) -> bool {
    let mut translation_weight = 1.0f32;
    let mut scale_weight = 1.0f32;
    // 平行移動の初期値は原典の零点定数 (台帳上は定数参照のみ。RA 検証対象として STATUS に明記)。
    let mut translation = [0.0f32; 3];
    let mut rotation = QuatValue { x: 0.0, y: 0.0, z: 0.0, w: 0.0 };
    let mut scale = 0.0f32;
    let mut has_translation = false;
    let mut has_rotation = false;
    let mut has_scale = false;
    let mut first_rotation = true;

    for item in items.iter_mut() {
        if !(item.has_interpolator() && item.normalized_weight() > 0.0) {
            continue;
        }
        let weight = item.normalized_weight();
        let mut item_time = update_time;
        if !item.get_time(&mut item_time) {
            translation_weight -= weight;
            scale_weight -= weight;
            continue;
        }
        match item.update(item_time) {
            Some(value) => {
                if value.translate[0] != INVALID_TIME {
                    has_translation = true;
                    for c in 0..3 {
                        translation[c] += weight * value.translate[c];
                    }
                } else {
                    translation_weight -= weight;
                }
                if value.rotate.y != INVALID_TIME {
                    let mut current = value.rotate;
                    if !first_rotation
                        && rotation.x * current.x
                            + rotation.y * current.y
                            + rotation.z * current.z
                            + rotation.w * current.w
                            < 0.0
                    {
                        current = QuatValue {
                            x: -current.x,
                            y: -current.y,
                            z: -current.z,
                            w: -current.w,
                        };
                    }
                    first_rotation = false;
                    has_rotation = true;
                    rotation.x += current.x * weight;
                    rotation.y += current.y * weight;
                    rotation.z += current.z * weight;
                    rotation.w += rounded_product(current.w, weight);
                }
                if value.scale != INVALID_TIME {
                    has_scale = true;
                    scale += value.scale * weight;
                } else {
                    scale_weight -= weight;
                }
            }
            None => {
                translation_weight -= weight;
                scale_weight -= weight;
            }
        }
    }

    result.translate = [INVALID_TIME; 3];
    result.rotate = QuatValue { x: INVALID_TIME, y: INVALID_TIME, z: INVALID_TIME, w: INVALID_TIME };
    result.scale = INVALID_TIME;

    if has_translation || has_rotation || has_scale {
        if translation_weight == 0.0 {
            has_translation = false;
        }
        if scale_weight < 0.0001 {
            has_scale = false;
        }
        if has_translation {
            let inv = 1.0f32 / translation_weight;
            result.translate = [
                translation[0] * inv,
                translation[1] * inv,
                translation[2] * inv,
            ];
        }
        if has_rotation {
            let length = (rotation.x * rotation.x
                + rotation.y * rotation.y
                + rotation.z * rotation.z
                + rotation.w * rotation.w)
                .sqrt();
            let inv = 1.0f32 / length;
            result.rotate = QuatValue {
                x: rotation.x * inv,
                y: rotation.y * inv,
                z: rotation.z * inv,
                w: rotation.w * inv,
            };
        }
        if has_scale {
            result.scale = scale / scale_weight;
        }
    }
    !(result.translate[0] == INVALID_TIME
        && result.rotate.x == INVALID_TIME
        && result.scale == INVALID_TIME)
}

/// 参照オブジェクト配列への項目設定 (台帳 G062:20)。
/// センチネル値との比較でセンチネル数を増減させ、参照カウントを付け替える。
pub struct RefObjectSlot {
    /// 参照カウント
    pub ref_count: i32,
    /// 破棄されたか (検証用に記録)
    pub destroyed: bool,
}

impl RefObjectSlot {
    /// 参照カウントを減らし、0 になったら破棄する。
    fn release(&mut self) {
        self.ref_count -= 1;
        if self.ref_count == 0 {
            self.destroyed = true;
        }
    }
}

/// センチネル付き配列。
pub struct SentinelRefArray {
    /// 項目列 (センチネルは None で表す)
    pub items: Vec<Option<usize>>,
    /// センチネル数
    pub sentinel_count: u16,
    /// 項目数
    pub count: u16,
}

impl SentinelRefArray {
    /// 項目設定。`objects` は参照カウントを持つ実体表、`value` は設定する実体番号。
    pub fn set_item(&mut self, objects: &mut [RefObjectSlot], index: usize, value: Option<usize>) {
        if index >= self.count as usize {
            self.count = (index + 1) as u16;
            if self.items.len() <= index {
                self.items.resize(index + 1, None);
            }
            if value.is_some() {
                self.sentinel_count += 1;
            }
        } else {
            if value.is_some() {
                if self.items[index].is_none() {
                    self.sentinel_count += 1;
                }
            } else if self.items[index].is_some() {
                self.sentinel_count -= 1;
            }
        }
        let old = self.items[index];
        if old != value {
            if let Some(old_id) = old {
                objects[old_id].release();
            }
            self.items[index] = value;
            if let Some(new_id) = value {
                objects[new_id].ref_count += 1;
            }
        }
    }
}

/// シーケンス登録 (台帳 G062:166)。
/// 名前を複写して名前列とシーケンス列の末尾へ追加し、そのインデックスを返す。
pub fn add_sequence(
    names: &mut Vec<String>,
    sequences: &mut Vec<u32>,
    name: &str,
    sequence: u32,
) -> u32 {
    let index = names.len() as u32;
    let copy = name.to_string();
    names.push(copy);
    sequences.push(sequence);
    index
}

/// シーケンス配列の拡張 (台帳 G061:140)。
/// IDタグ数が0なら false。制御ブロック数+IDタグ数の新配列を作り、
/// 既存分を先頭へ複写して差し替え、制御ブロック数を更新して true を返す。
pub fn grow_sequence_arrays<T: Clone + Default, U: Clone + Default>(
    interp_array: &mut Vec<T>,
    id_tags: &mut Vec<U>,
    num_controlled_blocks: &mut u32,
    num_id_tags: u32,
) -> bool {
    if num_id_tags == 0 {
        return false;
    }
    let new_size = (*num_controlled_blocks + num_id_tags) as usize;
    let mut new_interp = vec![T::default(); new_size];
    let mut new_tags = vec![U::default(); new_size];
    for i in 0..(*num_controlled_blocks as usize) {
        new_interp[i] = interp_array[i].clone();
        new_tags[i] = id_tags[i].clone();
    }
    *interp_array = new_interp;
    *id_tags = new_tags;
    *num_controlled_blocks = new_size as u32;
    true
}

/// シーケンス複製の制御項目 (台帳 G061:151)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SequenceControlItem {
    /// 補間器番号 (0 は無し)
    pub interpolator: u32,
    /// コントローラ番号 (0 は無し)
    pub controller: u32,
    /// ブレンドインデックス
    pub blend_index: u32,
    /// 優先度
    pub priority: i32,
}

/// シーケンス本体のスカラ部。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct SequenceScalars {
    /// 名前
    pub name: String,
    /// 重み
    pub weight: f32,
    /// テキストキー参照 (番号でモデル化)
    pub text_keys: u32,
    /// サイクル
    pub cycle: u32,
    /// 周波数
    pub frequency: f32,
    /// 開始
    pub begin: f32,
    /// 終了
    pub end: f32,
    /// ルート名
    pub root_name: String,
    /// 未知フィールド
    pub unk68: u32,
}

/// シーケンスの複製 (台帳 G061:151)。
/// 制御項目列とタグ列を新規確保し、補間器/コントローラを複製規則で付け替え、
/// スカラ部と注記列を複写する。複製操作自体はクロージャで受ける。
#[allow(clippy::too_many_arguments)]
pub fn clone_sequence<CI: FnMut(u32) -> u32 + ?Sized, CC: FnMut(u32) -> u32 + ?Sized, SI: FnMut(u32) -> u32 + ?Sized, TC: FnMut(u32) -> u32 + ?Sized>(
    src_controls: &[SequenceControlItem],
    src_tags: &[u32],
    src_scalars: &SequenceScalars,
    src_notes: &[u32],
    has_owner: bool,
    clone_interp: &mut CI,
    clone_controller: &mut CC,
    shallow_interp: &mut SI,
    copy_tag: &mut TC,
) -> (Vec<SequenceControlItem>, Vec<u32>, SequenceScalars, Vec<u32>) {
    let count = src_controls.len();
    let mut dest_controls = vec![SequenceControlItem::default(); count];
    let mut dest_tags = vec![0u32; count];
    for i in 0..count {
        let item = src_controls[i];
        if item.interpolator != 0 {
            if !has_owner {
                dest_controls[i].interpolator = clone_interp(item.interpolator);
            }
            if item.controller != 0 {
                dest_controls[i].controller = clone_controller(item.controller);
            } else {
                dest_controls[i].interpolator = shallow_interp(item.interpolator);
            }
            dest_controls[i].blend_index = item.blend_index;
            dest_controls[i].priority = item.priority;
            dest_tags[i] = copy_tag(src_tags[i]);
        }
    }
    let dest_scalars = src_scalars.clone();
    let dest_notes = src_notes.to_vec();
    (dest_controls, dest_tags, dest_scalars, dest_notes)
}

#[cfg(test)]
mod tests {
    use super::*;

    struct TestItem {
        weight: f32,
        value: Option<TransformValue>,
    }
    impl BlendItem for TestItem {
        fn normalized_weight(&self) -> f32 {
            self.weight
        }
        fn has_interpolator(&self) -> bool {
            true
        }
        fn get_time(&mut self, _out: &mut f32) -> bool {
            true
        }
        fn update(&mut self, _t: f32) -> Option<TransformValue> {
            self.value
        }
    }

    #[test]
    fn blend_single_item_translation_and_scale() {
        // 独立リテラル: 重み1の単一項目は値そのものが結果になる。
        let mut items = [TestItem {
            weight: 1.0,
            value: Some(TransformValue {
                translate: [2.0, 4.0, 6.0],
                rotate: QuatValue { x: INVALID_TIME, y: INVALID_TIME, z: 0.0, w: 1.0 },
                scale: 3.0,
            }),
        }];
        let mut result = TransformValue {
            translate: [0.0; 3],
            rotate: QuatValue { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            scale: 0.0,
        };
        assert!(blend_transform_update(&mut items, 0.0, &mut result));
        assert_eq!(result.translate, [2.0, 4.0, 6.0]);
        assert_eq!(result.scale, 3.0);
    }

    #[test]
    fn blend_no_valid_components_returns_false() {
        let mut items = [TestItem {
            weight: 1.0,
            value: Some(TransformValue {
                translate: [INVALID_TIME; 3],
                rotate: QuatValue { x: 0.0, y: INVALID_TIME, z: 0.0, w: 1.0 },
                scale: INVALID_TIME,
            }),
        }];
        let mut result = TransformValue {
            translate: [0.0; 3],
            rotate: QuatValue { x: 0.0, y: 0.0, z: 0.0, w: 1.0 },
            scale: 0.0,
        };
        assert!(!blend_transform_update(&mut items, 0.0, &mut result));
    }

    #[test]
    fn add_sequence_appends_and_returns_index() {
        let mut names = vec!["a".to_string()];
        let mut seqs = vec![10u32];
        let idx = add_sequence(&mut names, &mut seqs, "b", 20);
        assert_eq!(idx, 1);
        assert_eq!(names, ["a", "b"]);
        assert_eq!(seqs, [10, 20]);
    }

    #[test]
    fn grow_arrays_copies_existing_prefix() {
        let mut interp = vec![1u32, 2];
        let mut tags = vec![5u32, 6];
        let mut blocks = 2u32;
        assert!(grow_sequence_arrays(&mut interp, &mut tags, &mut blocks, 3));
        assert_eq!(blocks, 5);
        assert_eq!(interp, [1, 2, 0, 0, 0]);
        assert_eq!(tags, [5, 6, 0, 0, 0]);
    }

    #[test]
    fn grow_arrays_zero_tags_returns_false() {
        let mut interp = vec![1u32];
        let mut tags = vec![5u32];
        let mut blocks = 1u32;
        assert!(!grow_sequence_arrays(&mut interp, &mut tags, &mut blocks, 0));
    }

    #[test]
    fn set_item_beyond_count_grows_and_counts_sentinel() {
        // センチネル = None。実体を設定するとセンチネル数が増える原典規則の検証。
        let mut objects = [RefObjectSlot { ref_count: 0, destroyed: false }];
        let mut array = SentinelRefArray { items: vec![None], sentinel_count: 1, count: 1 };
        array.set_item(&mut objects, 0, Some(0));
        assert_eq!(array.sentinel_count, 2);
        assert_eq!(objects[0].ref_count, 1);
    }
}
