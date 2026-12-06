//! B020 バンドル共通の小さなモデル型。
//!
//! 文字列配列（容量・成長量を持つ追加専用配列）と参照カウント付き
//! 所有スロットは、パーティクル系コントローラの複数関数で同じ
//! 計算手順（空き確認→成長→配置、旧参照の解放→差し替え→新参照の加算）
//! を共有するため、ここに一元化する。

/// 容量付き文字列配列のモデル。
///
/// `size` が現在の要素数、`alloc` が確保済み容量、`grow_by` が
/// 容量不足時に確保する追加量を表す。実要素は `entries` に保持する。
#[derive(Debug, Clone, Default, PartialEq)]
pub struct StringArrayModel {
    /// 現在の要素数。
    pub size: u32,
    /// 確保済み容量。
    pub alloc: u32,
    /// 成長量。
    pub grow_by: u32,
    /// 実要素（名前文字列のモデル）。
    pub entries: Vec<String>,
}

impl StringArrayModel {
    /// 容量不足なら `size + grow_by` まで容量を広げる。
    pub fn ensure_capacity_for_current_size(&mut self) {
        if self.size >= self.alloc {
            self.alloc = self.size + self.grow_by;
        }
    }

    /// 末尾位置（現在の要素数）へ要素を置き、要素数を 1 増やす追加。
    pub fn add(&mut self, value: String) {
        self.ensure_capacity_for_current_size();
        let index = self.size as usize;
        if index < self.entries.len() {
            self.entries[index] = value;
        } else {
            self.entries.push(value);
        }
        self.size += 1;
    }

    /// 添字位置へ要素を置く（容量が足りなければ呼び出し側で広げる前提）。
    pub fn set_at(&mut self, index: u32, value: String) {
        let i = index as usize;
        if i < self.entries.len() {
            self.entries[i] = value;
        } else {
            while self.entries.len() < i {
                self.entries.push(String::new());
            }
            self.entries.push(value);
        }
    }

    /// 容量を指定サイズまで広げる（要素自体は増やさない）。
    pub fn set_size(&mut self, new_alloc: u32) {
        self.alloc = new_alloc;
    }
}

/// 参照カウント付きオブジェクトのモデル。
#[derive(Debug, Clone, PartialEq)]
pub struct RefCountedModel {
    /// オブジェクト識別子（ポインタの代わり）。
    pub id: u32,
    /// 参照カウント。
    pub ref_count: i32,
    /// 参照カウントが 0 になり破棄されたかどうか。
    pub deleted: bool,
}

impl RefCountedModel {
    /// 識別子と初期参照カウント 1 で作る。
    pub fn new(id: u32) -> Self {
        Self { id, ref_count: 1, deleted: false }
    }
}

/// 旧参照と新参照を差し替える共通手順。
///
/// 旧と新が同一なら何もしない。異なれば旧の参照カウントを減らし
/// （0 になれば破棄印を立てる）、スロットを新へ差し替え、新の
/// 参照カウントを増やす。差し替えが起きた場合は `true` を返す。
pub fn swap_ref_slot(slot: &mut Option<RefCountedModel>, new: Option<RefCountedModel>) -> bool {
    let same = match (&*slot, &new) {
        (Some(old), Some(n)) => old.id == n.id,
        (None, None) => true,
        _ => false,
    };
    if same {
        return false;
    }
    if let Some(old) = slot.as_mut() {
        old.ref_count -= 1;
        if old.ref_count == 0 {
            old.deleted = true;
        }
    }
    *slot = new;
    if let Some(n) = slot.as_mut() {
        n.ref_count += 1;
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;

    /// 容量 2・成長量 3 の配列へ 3 件追加すると容量は 2+3=5 相当へ広がる。
    #[test]
    fn string_array_grows_by_grow_by() {
        let mut a = StringArrayModel { size: 0, alloc: 2, grow_by: 3, entries: Vec::new() };
        a.add("x".to_string());
        a.add("y".to_string());
        a.add("z".to_string());
        assert_eq!(a.entries, vec!["x".to_string(), "y".to_string(), "z".to_string()]);
        assert_eq!(a.size, 3);
        assert_eq!(a.alloc, 5);
    }

    /// 同一識別子への差し替えは参照カウントを動かさない。
    #[test]
    fn swap_same_id_is_noop() {
        let mut slot = Some(RefCountedModel::new(7));
        assert!(!swap_ref_slot(&mut slot, Some(RefCountedModel::new(7))));
        assert_eq!(slot.as_ref().unwrap().ref_count, 1);
    }

    /// 別識別子への差し替えで旧は破棄され、新は参照カウント 2 になる
    /// （生成時の 1 に差し替え時の加算 1）。
    #[test]
    fn swap_replaces_and_counts() {
        let mut slot = Some(RefCountedModel::new(7));
        let old_ptr: *const RefCountedModel = slot.as_ref().unwrap();
        let _ = old_ptr;
        assert!(swap_ref_slot(&mut slot, Some(RefCountedModel::new(9))));
        assert_eq!(slot.as_ref().unwrap().id, 9);
        assert_eq!(slot.as_ref().unwrap().ref_count, 2);
    }
}
