//! 追加データリストの小さな構築・判定・値設定の下書き。
//! リスト操作（種別検索・追加・除去・確保）はシームとして表し、
//! 分岐と代入の順序を着地する。

/// 基底種別 10 で初期化される参照保持オブジェクトのモデル。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefHoldingObject {
    /// 基底へ渡した種別値（10）。
    pub base_kind: i32,
    /// 引数 a（オフセット 0x0c 相当）。
    pub field_a: i32,
    /// 引数 b のトークン（オフセット 0x10 相当、0 = 無し）。
    pub field_ref: u64,
    /// 0 で初期化されるフィールド（オフセット 0x18 相当）。
    pub field_zero: i32,
}

impl RefHoldingObject {
    /// 構築: 基底を 10 で初期化し、a と b を保存し、残り 1 フィールドを 0 にする。
    pub fn new(a: i32, b: u64) -> Self {
        Self { base_kind: 10, field_a: a, field_ref: b, field_zero: 0 }
    }
}

/// 種別値が「単純な対象」かどうかを判定する。
/// 引数が無し（None）なら真。種別が列挙された値のいずれかなら偽、それ以外は真。
pub fn is_simple_object_kind(kind: Option<u32>) -> bool {
    let mut r = true;
    if let Some(k) = kind {
        match k {
            1 | 2 | 4 | 12 | 15 | 16 | 17 | 21 | 41 | 52 | 64 | 75 | 82 | 84 | 85 | 88 => {
                r = false;
            }
            _ => {}
        }
    }
    r
}

/// 追加データリストのシーム。
pub trait ExtraDataSeams {
    /// 種別で検索する。見つかればその要素へのインデックスを返す。
    fn get_by_type(&mut self, kind: u32) -> Option<usize>;
    /// 要素を追加する（生成は呼び出し側表現）。
    fn add(&mut self, kind: u32, value_bits: u64);
    /// 要素を除去する。
    fn remove(&mut self, index: usize, delete: bool);
    /// 種別で確保済み要素を検索する（遮蔽平面用）。
    fn find_reserved(&mut self, kind: u32) -> Option<usize>;
    /// 新規要素を生成して登録する（遮蔽平面用）。
    fn create_and_register(&mut self, kind: u32) -> usize;
    /// 種別で要素を除去する（遮蔽平面用）。
    fn remove_by_type(&mut self, kind: u32);
    /// 要素へ削除シームを適用する（領域リストの差し替え時）。
    fn delete_element(&mut self, index: usize);
}

/// 課金系追加データ（種別 0x28）へ値を設定する。
/// 既存要素があればその値フィールドを書き換え、無ければ新規生成して追加する。
pub fn set_charge_value(
    seams: &mut dyn ExtraDataSeams,
    values: &mut [f32],
    value: f32,
) {
    match seams.get_by_type(0x28) {
        Some(i) => values[i] = value,
        None => seams.add(0x28, value.to_bits() as u64),
    }
}

/// 領域リスト系追加データ（種別 4）へリストを設定する。
/// リストが無し: 要素があれば除去して戻る。
/// 要素が無し: 新規生成して追加して戻る。
/// 既存要素あり: 旧リストがあり新リストと異なれば旧リストを削除し、最後に差し替える。
pub fn set_region_list(
    seams: &mut dyn ExtraDataSeams,
    lists: &mut [u64],
    list_token: u64,
    has_list: bool,
) {
    let extra = seams.get_by_type(4);
    if !has_list {
        if let Some(i) = extra {
            seams.remove(i, true);
        }
        return;
    }
    match extra {
        None => seams.add(4, list_token),
        Some(i) => {
            if lists[i] != 0 && lists[i] != list_token {
                seams.delete_element(i);
            }
            lists[i] = list_token;
        }
    }
}

/// 遮蔽平面系追加データ（種別 0x71）へ平面を設定する。
/// 平面が無し: 種別で除去する。
/// 平面あり: 確保済み要素があればそこへ、無ければ新規生成・登録してから平面を書く。
pub fn set_occlusion_plane(
    seams: &mut dyn ExtraDataSeams,
    planes: &mut [u64],
    plane_token: u64,
    has_plane: bool,
) {
    if has_plane {
        let i = match seams.find_reserved(0x71) {
            Some(i) => i,
            None => seams.create_and_register(0x71),
        };
        planes[i] = plane_token;
    } else {
        seams.remove_by_type(0x71);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Default)]
    struct Fake {
        found: Option<usize>,
        log: Vec<String>,
    }
    impl ExtraDataSeams for Fake {
        fn get_by_type(&mut self, kind: u32) -> Option<usize> {
            self.log.push(format!("get:{kind}"));
            self.found
        }
        fn add(&mut self, kind: u32, v: u64) {
            self.log.push(format!("add:{kind}:{v}"));
        }
        fn remove(&mut self, i: usize, d: bool) {
            self.log.push(format!("remove:{i}:{d}"));
        }
        fn find_reserved(&mut self, _k: u32) -> Option<usize> {
            self.found
        }
        fn create_and_register(&mut self, _k: u32) -> usize {
            self.log.push("create".into());
            3
        }
        fn remove_by_type(&mut self, k: u32) {
            self.log.push(format!("remove_by_type:{k}"));
        }
        fn delete_element(&mut self, i: usize) {
            self.log.push(format!("delete:{i}"));
        }
    }

    #[test]
    fn ref_holding_object_init() {
        let o = RefHoldingObject::new(5, 99);
        assert_eq!((o.base_kind, o.field_a, o.field_ref, o.field_zero), (10, 5, 99, 0));
    }

    #[test]
    fn simple_kind_table() {
        assert!(is_simple_object_kind(None));
        assert!(!is_simple_object_kind(Some(41)));
        assert!(!is_simple_object_kind(Some(88)));
        assert!(is_simple_object_kind(Some(3)));
    }

    #[test]
    fn charge_updates_existing_or_adds() {
        let mut f = Fake { found: Some(0), ..Default::default() };
        let mut vals = [0.0f32];
        set_charge_value(&mut f, &mut vals, 2.5);
        assert_eq!(vals[0], 2.5);
        let mut f2 = Fake::default();
        set_charge_value(&mut f2, &mut vals, 1.0);
        assert!(f2.log.iter().any(|l| l.starts_with("add:40:")));
    }

    #[test]
    fn region_list_paths() {
        // 無し＋既存 → 除去
        let mut f = Fake { found: Some(0), ..Default::default() };
        let mut lists = [7u64];
        set_region_list(&mut f, &mut lists, 0, false);
        assert!(f.log.contains(&"remove:0:true".to_string()));
        // 既存＋異なるリスト → 削除して差し替え
        let mut f = Fake { found: Some(0), ..Default::default() };
        set_region_list(&mut f, &mut lists, 9, true);
        assert!(f.log.contains(&"delete:0".to_string()));
        assert_eq!(lists[0], 9);
        // 既存＋同じリスト → 削除なし
        let mut f = Fake { found: Some(0), ..Default::default() };
        set_region_list(&mut f, &mut lists, 9, true);
        assert!(!f.log.contains(&"delete:0".to_string()));
    }

    #[test]
    fn occlusion_plane_paths() {
        let mut f = Fake::default();
        let mut planes = [0u64; 4];
        set_occlusion_plane(&mut f, &mut planes, 55, true);
        assert_eq!(planes[3], 55);
        set_occlusion_plane(&mut f, &mut planes, 0, false);
        assert!(f.log.contains(&"remove_by_type:113".to_string()));
    }
}
