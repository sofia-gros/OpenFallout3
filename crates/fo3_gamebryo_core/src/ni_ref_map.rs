//! 参照カウント付きオブジェクトの付け替えと、キー探索のモデル。
//!
//! スマートポインタ付け替え手順: 旧と新が異なれば、旧を減算し
//! (0 で解放呼び出し)、新を格納して加算する。同じものへの
//! 付け替えは何もしない。
//!
//! ハッシュでシェーダを探す: バケット連結を走査し、
//! (ノードの加算値 + オブジェクトのハッシュ値) を述語シームへ渡す。
//! 一致したら出力スロットへ付け替え手順で差し替え、
//! 見つけたとして打ち切る。
//!
//! キーで取得: 連結を走査しキーが一致したエントリのオブジェクトへ
//! 同じ付け替え手順を適用する。

/// 参照カウント付きオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefCounted {
    /// 参照カウンタ。
    pub ref_count: i32,
    /// 解放 (Release/Destroy) 呼び出し回数。
    pub release_calls: u32,
}

/// スマートポインタ付け替え手順: 旧と新が異なれば、旧を減算し
/// (0 で解放)、新を格納して加算する。
pub fn replace_ref(
    slot: &mut Option<usize>,
    new: Option<usize>,
    objects: &mut [RefCounted],
) {
    let old = *slot;
    if old != new {
        if let Some(old_idx) = old {
            objects[old_idx].ref_count -= 1;
            if objects[old_idx].ref_count == 0 {
                objects[old_idx].release_calls += 1;
            }
        }
        *slot = new;
        if let Some(new_idx) = new {
            objects[new_idx].ref_count += 1;
        }
    }
}

/// シェーダ探索ノード。
#[derive(Debug)]
pub struct ShaderNode {
    /// オブジェクト番号。
    pub object: usize,
    /// オブジェクトのハッシュ値。
    pub object_hash: i32,
    /// ノード側の加算値。
    pub extra: i32,
    /// 次ノード。
    pub next: Option<Box<ShaderNode>>,
}

/// ハッシュでシェーダを探す。一致述語はシーム。
pub fn find_shader_by_hash(
    bucket_head: &Option<Box<ShaderNode>>,
    key: i32,
    out: &mut Option<usize>,
    objects: &mut [RefCounted],
    matches: &dyn Fn(i32, i32) -> bool,
) -> bool {
    let mut node = bucket_head;
    let mut found = false;
    while let Some(current) = node {
        let value = current.extra.wrapping_add(current.object_hash);
        if matches(key, value) {
            replace_ref(out, Some(current.object), objects);
            found = true;
            break;
        }
        node = &current.next;
    }
    found
}

/// 重み付き表のエントリ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct WeightedEntry {
    /// キー。
    pub key: u32,
    /// オブジェクト番号 (なしは u32::MAX)。
    pub object: u32,
}

/// 重み付き表ノード。
#[derive(Debug)]
pub struct WeightedNode {
    /// 先頭エントリ。
    pub entry: WeightedEntry,
    /// 次ノード。
    pub next: Option<Box<WeightedNode>>,
}

/// キーで取得し、出力参照を付け替える。
pub fn get_by_key(
    bucket_head: &Option<Box<WeightedNode>>,
    key: u32,
    out: &mut Option<usize>,
    objects: &mut [RefCounted],
) -> bool {
    let mut node = bucket_head;
    let mut result = false;
    while let Some(current) = node {
        if key == current.entry.key {
            let new = if current.entry.object == u32::MAX {
                None
            } else {
                Some(current.entry.object as usize)
            };
            replace_ref(out, new, objects);
            result = true;
            break;
        }
        node = &current.next;
    }
    result
}


#[cfg(test)]
mod tests {
    use super::*;
#[test]
    fn replace_ref_counts() {
        let mut objects = [RefCounted { ref_count: 1, release_calls: 0 }; 3];
        let mut slot = Some(0usize);
        replace_ref(&mut slot, Some(1), &mut objects);
        assert_eq!(objects[0].ref_count, 0);
        assert_eq!(objects[0].release_calls, 1);
        assert_eq!(objects[1].ref_count, 2);
        // 同じものへの付け替えは何もしない
        replace_ref(&mut slot, Some(1), &mut objects);
        assert_eq!(objects[1].ref_count, 2);
    }

#[test]
    fn find_shader_uses_predicate_and_replaces() {
        let head = Some(Box::new(ShaderNode {
            object: 0,
            object_hash: 100,
            extra: 5,
            next: Some(Box::new(ShaderNode {
                object: 1,
                object_hash: 200,
                extra: 7,
                next: None,
            })),
        }));
        let mut objects = [RefCounted { ref_count: 1, release_calls: 0 }; 2];
        let mut out = None;
        let found = find_shader_by_hash(&head, 207, &mut out, &mut objects, &|k, v| k == v);
        assert!(found);
        assert_eq!(out, Some(1));
        assert_eq!(objects[1].ref_count, 2);
    }

#[test]
    fn get_by_key_hit_and_miss() {
        let head = Some(Box::new(WeightedNode {
            entry: WeightedEntry { key: 42, object: 0 },
            next: None,
        }));
        let mut objects = [RefCounted { ref_count: 0, release_calls: 0 }; 1];
        let mut out = None;
        assert!(get_by_key(&head, 42, &mut out, &mut objects));
        assert_eq!(out, Some(0));
        assert_eq!(objects[0].ref_count, 1);
        assert!(!get_by_key(&head, 43, &mut out, &mut objects));
    }

}
