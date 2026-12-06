//! 粒子システム修飾子群の下書き: 名前テーブル取得、閲覧用文字列、
//! リンク、メンバ複製、複製後処理、等価判定、バイナリ書出し、生成。

/// 名前テーブル取得の中核: グローバルな引数名テーブルへの参照をそのまま返す。
pub fn modifier_name_table<'a>(table: &'a [&'a str]) -> &'a [&'a str] {
    table
}

/// 閲覧用文字列の中核: 基底（シーム）の後、見出し文字列、名前付き文字列、
/// 順序付き文字列の3件を追加する。
pub fn modifier_viewer_strings(name: &str, order: u32) -> Vec<String> {
    vec![format!("name: {}", name), format!("order: {}", order)]
}

/// リンクの中核順序: 基底リンクの後、読み込まれた対象を取得する（破棄）。
pub fn modifier_link_order() -> [&'static str; 2] {
    ["base_link", "get_loaded_object"]
}

/// 名前ハンドル複製の結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NameCopy {
    /// 元ハンドルの参照を上げたか
    pub incremented_src: bool,
    /// 旧ハンドルの参照を下げたか
    pub decremented_old: bool,
}

/// メンバ複製の中核: 基底複製（シーム）の後、名前ハンドルが違えば
/// 空でない元を上げ、空でない旧を下げて差し替える。
/// その後に順序と有効フラグをコピーする。
/// 戻り値は (名前処理, コピーされた順序, コピーされた有効)。
pub fn copy_modifier_member_data(
    src_name: u64,
    dst_name: u64,
    empty_handle: u64,
    src_order: u32,
    src_active: bool,
) -> (NameCopy, u32, bool) {
    let mut nc = NameCopy { incremented_src: false, decremented_old: false };
    if dst_name != src_name {
        if src_name != empty_handle {
            nc.incremented_src = true;
        }
        if dst_name != empty_handle {
            nc.decremented_old = true;
        }
    }
    (nc, src_order, src_active)
}

/// 複製後処理の中核: 基底（シーム）の後、複製対応表から自分の複製先を
/// 引き、対象の複製も引いて複製先の対象へ入れる。
/// 戻り値は複製先へ入る対象の複製識別子。
pub fn process_clone_target(clone_of_target: u64) -> u64 {
    clone_of_target
}

/// 等価判定の中核: 同一判定（シーム）が真で、+8 の値、+0xC の値、
/// +0x14 のバイトが全て等しければ真。
pub fn modifier_is_equal(same_as: bool, a: (u64, u32, u8), b: (u64, u32, u8)) -> bool {
    same_as && a.0 == b.0 && a.1 == b.1 && a.2 == b.2
}

/// バイナリ書出しの中核順序: 基底、名前リンク、順序、対象保存、有効（真偽）。
pub fn modifier_save_order() -> [&'static str; 5] {
    ["base", "name_link", "order", "target", "active"]
}

/// 修飾子の生成結果。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ModifierInit {
    /// 名前ハンドル（処理後）
    pub name: u64,
    /// 名前参照を上げたか
    pub incremented_new: bool,
    /// 旧（空）名前の参照を下げたか（空なので通常は偽）
    pub decremented_old: bool,
    /// 順序
    pub order: u32,
    /// 対象（無し）
    pub has_target: bool,
    /// 有効（真）
    pub active: bool,
}

/// 生成の中核: 名前は空マーカーで初期化され、順序・対象なし・有効真を
/// 設定した後、新名前が違えば、空でない新名前を上げ、空でない旧名前を
/// 下げて差し替える。
pub fn init_modifier(new_name: u64, new_order: u32, empty_handle: u64) -> ModifierInit {
    let mut name = empty_handle;
    let mut inc = false;
    let mut dec = false;
    if name != new_name {
        if new_name != empty_handle {
            inc = true;
        }
        if name != empty_handle {
            dec = true;
        }
        name = new_name;
    }
    ModifierInit { name, incremented_new: inc, decremented_old: dec, order: new_order, has_target: false, active: true }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn name_copy_rules() {
        let (nc, order, active) = copy_modifier_member_data(5, 9, 0, 3, true);
        assert!(nc.incremented_src && nc.decremented_old);
        assert_eq!((order, active), (3, true));
        let (nc2, _, _) = copy_modifier_member_data(5, 5, 0, 3, true);
        assert!(!nc2.incremented_src && !nc2.decremented_old);
        let (nc3, _, _) = copy_modifier_member_data(0, 9, 0, 3, true);
        assert!(!nc3.incremented_src && nc3.decremented_old);
    }
    #[test]
    fn init_and_equal() {
        let m = init_modifier(7, 2, 0);
        assert_eq!(m.name, 7);
        assert!(m.incremented_new && !m.decremented_old && m.active && !m.has_target);
        assert_eq!(init_modifier(0, 2, 0).name, 0);
        assert!(modifier_is_equal(true, (1, 2, 3), (1, 2, 3)));
        assert!(!modifier_is_equal(true, (1, 2, 3), (1, 2, 4)));
        assert_eq!(modifier_name_table(&["a", "b"]), &["a", "b"]);
        assert_eq!(modifier_save_order()[4], "active");
    }
}
