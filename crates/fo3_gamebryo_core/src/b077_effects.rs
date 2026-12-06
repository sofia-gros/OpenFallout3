//! 効果・複製・走査まわりの下書き群。

/// 複製される効果の保持値。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EffectState {
    /// テクスチャ参照。
    pub texture: usize,
    /// パレット参照。
    pub palette: usize,
    /// テクスチャクランプ種別。
    pub texture_clamp: i32,
    /// テクスチャフィルタ種別。
    pub texture_filter: i32,
    /// フラグ群。
    pub flags: i32,
}

impl EffectState {
    /// 基底コピー (シーム) の後に自フィールドを相手へコピーする。
    pub fn clone_to(&self, dest: &mut EffectState, base_copy: impl FnOnce(&mut EffectState)) {
        base_copy(dest);
        dest.texture = self.texture;
        dest.palette = self.palette;
        dest.texture_clamp = self.texture_clamp;
        dest.texture_filter = self.texture_filter;
        dest.flags = self.flags;
    }
}

/// メモリ文脈ガードのシーム付きで新規複製を作る。
pub fn clone_object(
    source: &EffectState,
    guard: impl FnOnce(u32),
    base_copy: impl Fn(&mut EffectState),
) -> Box<EffectState> {
    guard(0x1c);
    let mut pk = Box::new(EffectState::default());
    source.clone_to(&mut pk, base_copy);
    pk
}

/// 文字列所有者 (キー対で照合される)。
#[derive(Clone, Debug, PartialEq)]
pub struct StringOwner {
    /// キーA。
    pub key_a: u32,
    /// キーB。
    pub key_b: u32,
    /// 文字列群。
    pub strings: Vec<String>,
}

/// バケット: 所有者リストと文字列表を持つ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Bucket {
    /// 所有者のリスト。
    pub owners: Vec<StringOwner>,
    /// 残っている文字列表 (削除対象はここから外れる)。
    pub string_table: Vec<String>,
}

/// キー対が一致する所有者を全バケットから取り除く。
/// バケット走査→リスト走査の順序と、一致時の文字列削除→要素削除の順序を保つ。
pub fn remove_matching_owners(buckets: &mut [Bucket], a: u32, b: u32, count_nonempty: bool) {
    if !count_nonempty {
        return;
    }
    for bucket in buckets.iter_mut() {
        let mut pos = 0;
        while pos < bucket.owners.len() {
            let owner = &bucket.owners[pos];
            if owner.key_a == a && owner.key_b == b {
                let strings = owner.strings.clone();
                for s in &strings {
                    bucket.string_table.retain(|t| t != s);
                }
                bucket.owners.remove(pos);
                // 削除後は同じ位置に次の要素が来るため pos は進めない。
            } else {
                pos += 1;
            }
        }
    }
}

/// 訪問対象オブジェクト。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct VisitObject {
    /// 識別子。
    pub id: usize,
    /// 種別Aに一致するか。
    pub is_kind_a: bool,
}

/// 受信側: 0番の要素を取り出す。
pub trait Receiver {
    /// 0番要素 (呼び出しごとに評価される)。
    fn get_zero(&self) -> Option<VisitObject>;
}

/// 訪問の所有者。
pub struct VisitOwner<'a> {
    /// 本体オブジェクト。
    pub obj: Option<VisitObject>,
    /// 受信側0..3。
    pub receivers: [Option<&'a dyn Receiver>; 4],
}

impl VisitOwner<'_> {
    /// 本体→受信側0..3の順に訪問コールバックを呼ぶ。
    /// 本体が種別Aでない場合は種別B判定 (シーム) を結果を捨てて呼ぶ。
    /// 受信側は「取り出し結果が有るか」の判定と実取り出しで2回評価される。
    pub fn visit_objects(
        &self,
        kind_b_check: impl Fn(VisitObject),
        mut visit: impl FnMut(VisitObject, i32),
    ) {
        if let Some(o) = self.obj {
            if !o.is_kind_a {
                kind_b_check(o);
            }
            visit(o, 0);
        }
        for r in self.receivers.iter().flatten() {
            if r.get_zero().is_some() {
                let p = r.get_zero().expect("判定直後の取り出し");
                visit(p, 0);
            }
        }
    }
}

/// 生成される実体 (0x150バイト級)。
#[derive(Clone, Debug, PartialEq)]
pub struct EntityObject {
    /// 初期化に渡された文脈値。
    pub context: i32,
}

/// 文脈付きで実体を確保し、初期化シームを呼んで返す。
pub fn create_entity(context: i32, init: impl FnOnce(&mut EntityObject, i32)) -> Box<EntityObject> {
    let mut obj = Box::new(EntityObject { context: 0 });
    init(&mut obj, context);
    obj
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn clone_flow() {
        let src = EffectState { texture: 1, palette: 2, texture_clamp: 3, texture_filter: 4, flags: 5 };
        let out = clone_object(&src, |_| {}, |_| {});
        assert_eq!(*out, src);
    }
    #[test]
    fn remove_owners() {
        let mut buckets = vec![Bucket {
            owners: vec![
                StringOwner { key_a: 1, key_b: 2, strings: vec!["x".into()] },
                StringOwner { key_a: 9, key_b: 9, strings: vec!["y".into()] },
            ],
            string_table: vec!["x".into(), "y".into()],
        }];
        remove_matching_owners(&mut buckets, 1, 2, true);
        assert_eq!(buckets[0].owners.len(), 1);
        assert_eq!(buckets[0].string_table, vec!["y".to_string()]);
        remove_matching_owners(&mut buckets, 9, 9, false);
        assert_eq!(buckets[0].owners.len(), 1);
    }
    #[test]
    fn visit_order() {
        struct R(Option<VisitObject>);
        impl Receiver for R {
            fn get_zero(&self) -> Option<VisitObject> {
                self.0
            }
        }
        let r0 = R(Some(VisitObject { id: 5, is_kind_a: true }));
        let owner = VisitOwner {
            obj: Some(VisitObject { id: 1, is_kind_a: false }),
            receivers: [Some(&r0), None, None, None],
        };
        let seen = RefCell::new(Vec::new());
        owner.visit_objects(|_| {}, |o, _| seen.borrow_mut().push(o.id));
        assert_eq!(*seen.borrow(), vec![1, 5]);
    }
}
