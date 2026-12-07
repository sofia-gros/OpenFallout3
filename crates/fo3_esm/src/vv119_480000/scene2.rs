//! アニメーション適用と統計保存。正典根拠: vv-117/canon/0049db10.txt,
//! 0049dd00.txt, 0049e2c0.txt。

/// クォータニオン変換値。無効マーカーは -FLT_MAX。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct QuatTransform {
    /// 平行移動。
    pub translate: [f32; 3],
    /// 回転 (w, x, y, z)。
    pub rotate: [f32; 4],
    /// スケール。
    pub scale: f32,
}

impl QuatTransform {
    /// 初期化 (外部ヘルパーのモデル: 全要素を無効マーカーにする)。
    pub fn invalid() -> QuatTransform {
        QuatTransform {
            translate: [-f32::MAX; 3],
            rotate: [-f32::MAX; 4],
            scale: -f32::MAX,
        }
    }
    /// 平行移動が有効か (x が無効マーカーでない)。
    pub fn translate_valid(&self) -> bool {
        self.translate[0] != -f32::MAX
    }
    /// 回転が有効か (x が無効マーカーでない)。
    pub fn rotate_valid(&self) -> bool {
        self.rotate[1] != -f32::MAX
    }
    /// スケールが有効か。
    pub fn scale_valid(&self) -> bool {
        self.scale != -f32::MAX
    }
}

/// 適用先オブジェクト。
#[derive(Clone, PartialEq, Debug)]
pub struct AVObject {
    /// フラグ (bit1 判定)。
    pub flags: u32,
    /// 回転行列。
    pub rotate: [f32; 9],
    /// 平行移動。
    pub translate: [f32; 3],
    /// スケール。
    pub scale: f32,
}

impl AVObject {
    /// bit1 が立っているか。
    pub fn flag1(&self) -> bool {
        (self.flags >> 1) & 1 == 1
    }
}

/// 補間器 (更新が値を書き換え、成否を返す)。
pub trait Interpolator {
    /// 時刻で更新し、値を書いたら true。
    fn update(&mut self, time: f32, value: &mut QuatTransform) -> bool;
}

/// クォータニオン→行列変換 (外部ヘルパー)。
pub trait QuatToMatrix {
    /// 変換する。
    fn convert(&mut self, quat: &[f32; 4]) -> [f32; 9];
}

/// シーケンス。
pub struct Sequence {
    /// フラグ (bit3 がアクティブ)。
    pub flags: u16,
    /// 補間器列。
    pub interpolators: Vec<Box<dyn Interpolator>>,
    /// 適用先列。
    pub targets: Vec<Option<AVObject>>,
}

fn apply_one(
    seq_interp: &mut dyn Interpolator,
    target: &mut AVObject,
    time: f32,
    value: &mut QuatTransform,
    converter: &mut dyn QuatToMatrix,
) {
    if seq_interp.update(time, value) {
        if value.translate_valid() {
            target.translate = value.translate;
        }
        if value.rotate_valid() {
            target.rotate = converter.convert(&value.rotate);
        }
        if value.scale_valid() {
            target.scale = value.scale.abs();
        }
    }
}

/// 正典 0049db10: シーケンス適用。アクティブでなければ即戻り、件数 0
/// でも戻る。変換値を初期化し、最後の要素以外は all の真偽と対象の
/// bit1 で振り分けて (all なら bit1 を飛ばし、all でなければ bit1 の
/// 無いものを飛ばす) 適用する。最後の要素は all でない場合に bit1 が
/// 無ければ全体を打ち切って戻り、それ以外は適用する (all の場合は
/// bit1 でも適用される正典の形)。
pub fn sequence_apply(
    seq: &mut Sequence,
    time: f32,
    all: bool,
    converter: &mut dyn QuatToMatrix,
) {
    if (seq.flags >> 3) & 1 == 0 {
        return;
    }
    let n = seq.interpolators.len();
    if n == 0 {
        return;
    }
    let mut value = QuatTransform::invalid();
    let last = n - 1;
    for i in 0..last {
        let skip = match &seq.targets[i] {
            None => true,
            Some(t) => {
                if !all {
                    !t.flag1()
                } else {
                    t.flag1()
                }
            }
        };
        if skip {
            continue;
        }
        let (interp, target) = {
            let target = seq.targets[i].as_mut().unwrap();
            (&mut seq.interpolators[i], target)
        };
        // 補間器と適用先は別の列なので、借用を分けて渡す。
        let interp_ref: &mut dyn Interpolator = interp.as_mut();
        apply_one(interp_ref, target, time, &mut value, converter);
    }
    if let Some(t) = &seq.targets[last] {
        if !all && !t.flag1() {
            return;
        }
    } else {
        return;
    }
    let target = seq.targets[last].as_mut().unwrap();
    let interp_ref: &mut dyn Interpolator = seq.interpolators[last].as_mut();
    apply_one(interp_ref, target, time, &mut value, converter);
}

/// 更新オブジェクト。
pub struct UpdateObject {
    /// コントローラを持つか。
    pub has_controllers: bool,
    /// プロパティ更新の記録。
    pub property_updates: Vec<u32>,
    /// コントローラ更新の記録。
    pub controller_updates: Vec<u32>,
}

/// 更新所有者。
pub struct UpdateOwner {
    /// プロパティ更新フラグ。
    pub updates_properties: bool,
    /// プロパティ対象 (オブジェクト添字、無い場合もある)。
    pub properties: Vec<Option<usize>>,
    /// コントローラ対象 (オブジェクト添字)。
    pub controllers: Vec<usize>,
    /// オブジェクト群。
    pub objects: Vec<UpdateObject>,
}

/// 正典 0049dd00: プロパティ有効かつ所有者がプロパティ更新対象の
/// ときだけ、プロパティ列を辿り (次を先に控えてから) オブジェクトが
/// ありコントローラを持つものへプロパティ更新を行う。続けて
/// コントローラ列の全オブジェクトへコントローラ更新を行う。
pub fn update_owner(owner: &mut UpdateOwner, time: u32, properties_enabled: bool) {
    if properties_enabled && owner.updates_properties {
        for entry in owner.properties.clone() {
            if let Some(idx) = entry {
                if owner.objects[idx].has_controllers {
                    owner.objects[idx].property_updates.push(time);
                }
            }
        }
    }
    for idx in owner.controllers.clone() {
        owner.objects[idx].controller_updates.push(time);
    }
}

/// 統計保存ストリーム (2 種類の書き込みと後埋め)。
pub trait StatSaver {
    /// 通常書き込み。
    fn write_plain(&mut self, bytes: &[u8]);
    /// 登録付き書き込み。
    fn write_registered(&mut self, bytes: &[u8]);
    /// 件数の後埋め (保存開始時に控えた位置へ書く)。
    fn backpatch_count(&mut self, count: i16);
}

/// 保存アイテム。
pub struct StatSaveItem {
    /// ID (unk0c)。
    pub id: i32,
    /// 値 (unk28)。
    pub value: f32,
}

/// 正典 0049e2c0: 統計の保存。件数 0 を 2 バイトで仮書きし、ホルダが
/// あればそのリストを辿る (次が無く要素も無いノードで打ち切る)。
/// 要素があればその ID と値を、無ければ 0 と 0.0 を使い、ID は
/// 登録付き書き込み、値は通常書き込みで各 4 バイト書いて件数を
/// 増やす。最後に件数を (short へ変換して) 仮書き位置へ後埋めする。
pub fn save_stats(holder_items: Option<&[Option<StatSaveItem>]>, saver: &mut dyn StatSaver) {
    let mut count: i32 = 0;
    saver.write_plain(&0i16.to_le_bytes());
    if let Some(items) = holder_items {
        for (idx, item) in items.iter().enumerate() {
            // 次が無く要素も無い末尾ノードで打ち切る正典の形。
            if item.is_none() && idx + 1 == items.len() {
                break;
            }
            let (id, value) = match item {
                Some(it) => (it.id, it.value),
                None => (0, 0.0),
            };
            saver.write_registered(&id.to_le_bytes());
            saver.write_plain(&value.to_le_bytes());
            count += 1;
        }
    }
    saver.backpatch_count(count as i16);
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Interp {
        writes: bool,
    }
    impl Interpolator for Interp {
        fn update(&mut self, _time: f32, value: &mut QuatTransform) -> bool {
            if self.writes {
                value.translate = [1.0, 2.0, 3.0];
                value.scale = -2.5;
            }
            self.writes
        }
    }
    struct Conv;
    impl QuatToMatrix for Conv {
        fn convert(&mut self, _quat: &[f32; 4]) -> [f32; 9] {
            [9.0; 9]
        }
    }

    fn obj(flags: u32) -> AVObject {
        AVObject { flags, rotate: [0.0; 9], translate: [0.0; 3], scale: 1.0 }
    }

    #[test]
    fn sequence_filtering() {
        let mut seq = Sequence {
            flags: 1 << 3,
            interpolators: vec![
                Box::new(Interp { writes: true }),
                Box::new(Interp { writes: true }),
                Box::new(Interp { writes: true }),
            ],
            targets: vec![Some(obj(0)), Some(obj(2)), Some(obj(0))],
        };
        // all=false: bit1 のある要素 (index 1) だけ適用。末尾は bit1 が
        // 無いので打ち切り。
        sequence_apply(&mut seq, 0.0, false, &mut Conv);
        assert_eq!(seq.targets[0].as_ref().unwrap().translate, [0.0; 3]);
        assert_eq!(seq.targets[1].as_ref().unwrap().translate, [1.0, 2.0, 3.0]);
        assert_eq!(seq.targets[1].as_ref().unwrap().scale, 2.5);
        // all=true: bit1 の無い要素が対象。末尾も適用される。
        sequence_apply(&mut seq, 0.0, true, &mut Conv);
        assert_eq!(seq.targets[0].as_ref().unwrap().translate, [1.0, 2.0, 3.0]);
        assert_eq!(seq.targets[2].as_ref().unwrap().translate, [1.0, 2.0, 3.0]);
        // 非アクティブは無反応
        seq.flags = 0;
        seq.targets[0].as_mut().unwrap().translate = [0.0; 3];
        sequence_apply(&mut seq, 0.0, true, &mut Conv);
        assert_eq!(seq.targets[0].as_ref().unwrap().translate, [0.0; 3]);
    }

    #[test]
    fn update_owner_paths() {
        let mut owner = UpdateOwner {
            updates_properties: true,
            properties: vec![Some(0), None, Some(1)],
            controllers: vec![0, 1],
            objects: vec![
                UpdateObject { has_controllers: true, property_updates: vec![], controller_updates: vec![] },
                UpdateObject { has_controllers: false, property_updates: vec![], controller_updates: vec![] },
            ],
        };
        update_owner(&mut owner, 7, true);
        assert_eq!(owner.objects[0].property_updates, vec![7]);
        assert!(owner.objects[1].property_updates.is_empty());
        assert_eq!(owner.objects[0].controller_updates, vec![7]);
        assert_eq!(owner.objects[1].controller_updates, vec![7]);
    }

    struct Saver {
        plain: Vec<u8>,
        registered: Vec<u8>,
        backpatched: Option<i16>,
    }
    impl StatSaver for Saver {
        fn write_plain(&mut self, bytes: &[u8]) {
            self.plain.extend_from_slice(bytes);
        }
        fn write_registered(&mut self, bytes: &[u8]) {
            self.registered.extend_from_slice(bytes);
        }
        fn backpatch_count(&mut self, count: i16) {
            self.backpatched = Some(count);
        }
    }

    #[test]
    fn save_stats_counts() {
        // 中間の要素なしノードは 0 / 0.0 で処理される
        let items = vec![
            Some(StatSaveItem { id: 5, value: 1.5 }),
            None,
            Some(StatSaveItem { id: 7, value: 2.5 }),
        ];
        let mut s = Saver { plain: vec![], registered: vec![], backpatched: None };
        save_stats(Some(&items), &mut s);
        assert_eq!(s.backpatched, Some(3));
        assert_eq!(s.registered.len(), 12);
        // 仮書き 2 バイト + 値 3 件分 12 バイト
        assert_eq!(s.plain.len(), 2 + 12);
        // 末尾の要素なしノードは打ち切られる
        let items2 = vec![Some(StatSaveItem { id: 5, value: 1.5 }), None];
        let mut s3 = Saver { plain: vec![], registered: vec![], backpatched: None };
        save_stats(Some(&items2), &mut s3);
        assert_eq!(s3.backpatched, Some(1));
        let mut s2 = Saver { plain: vec![], registered: vec![], backpatched: None };
        save_stats(None, &mut s2);
        assert_eq!(s2.backpatched, Some(0));
    }
}
