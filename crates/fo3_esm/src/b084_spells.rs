//! B084 呪文リスト群。

/// 呪文タグ 'SPLO'。
pub const SPELL_TAG: u32 = 0x4f4c_5053;

/// リスト保存対象の選別（L575）。
/// フラグのビット5が立っていないエントリのフォームIDを、2つの一覧の順で集める。
pub fn spell_save_ids(first: &[(u32, u32)], second: &[(u32, u32)]) -> Vec<u32> {
    let mut out = Vec::new();
    for list in [first, second] {
        for (flags, id) in list {
            if (flags >> 5) & 1 == 0 {
                out.push(*id);
            }
        }
    }
    out
}

/// 保存サイズ計算（L577）。
///
/// フラグ 0x10 が無ければ 0。あれば基礎値（ブロック有効時6、常に+2）に
/// 両一覧の件数×4 を加えたものを short として返す。
pub fn spell_save_size(flags: u8, block_enabled: bool, first: &[Option<u32>], second: &[Option<u32>]) -> i16 {
    if flags & 0x10 == 0 {
        return 0;
    }
    let mut base: i32 = 0;
    if block_enabled {
        base = 6;
    }
    base += 2;
    let count1 = first.iter().filter(|x| x.is_some()).count() as i32;
    let idx = base + count1 * 4;
    let count2 = second.iter().filter(|x| x.is_some()).count() as i32;
    (idx + count2 * 4) as i16
}

/// ブロックヘッダ 'BLOK'。
pub const BLOCK_TAG: u32 = 0x424c_4f4b;

/// 保存ストリームへの書込み列の計画（L578・核）。
/// フラグ 0x10 がある場合のみ、両一覧のID列を順に書き、件数を数える。
pub fn spell_save_write_plan(flags: u32, first: &[Option<u32>], second: &[Option<u32>]) -> Vec<u32> {
    if flags & 0x10 == 0 {
        return Vec::new();
    }
    let mut out = Vec::new();
    for list in [first, second] {
        for item in list {
            if let Some(id) = item {
                out.push(*id);
            }
        }
    }
    out
}

/// 条件付きコピー（L579）。
/// 引数フラグのビット4が立っていれば、2つの一覧を順に送り、各件数を通知する。
pub fn conditional_copy(flag_bits: u32, first: &[Option<u32>], second: &[Option<u32>], mut emit: impl FnMut(u32), mut set_count: impl FnMut(usize)) {
    if (flag_bits >> 4) & 1 == 1 {
        for list in [first, second] {
            let mut count = 0usize;
            for item in list {
                if let Some(v) = item {
                    emit(*v);
                    count += 1;
                }
            }
            set_count(count);
        }
    }
}

/// 重複なし追加（L580）。
/// 空なら false、既にあれば false、無ければ末尾へ追加して true。
/// プレイヤー一覧そのものへの追加時は追加通知対象になる。
pub fn add_unique(list: &mut Vec<u32>, item: Option<u32>) -> bool {
    let Some(v) = item else { return false };
    if list.contains(&v) {
        return false;
    }
    list.push(v);
    true
}

/// レベル呪文側の重複なし追加（L581）。
/// プレイヤー一覧そのものなら（重複以前に）false を返す点が通常追加と異なる。
pub fn add_unique_leveled(list: &mut Vec<u32>, item: Option<u32>, is_player_list: bool) -> bool {
    let Some(v) = item else { return false };
    if is_player_list {
        return false;
    }
    if list.contains(&v) {
        return false;
    }
    list.push(v);
    true
}

/// フォーム種別による振り分け追加（L582）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum SpellFormKind {
    /// 通常呪文。
    Spell,
    /// レベル呪文。
    LeveledSpell,
    /// その他。
    Other,
}

/// グローバル抑制フラグがある場合は種別によらず通常追加へ回す（L582）。
pub fn add_spell_form(kind: SpellFormKind, suppress_flag: bool) -> Option<&'static str> {
    if suppress_flag {
        return Some("spell");
    }
    match kind {
        SpellFormKind::Spell => Some("spell"),
        SpellFormKind::LeveledSpell => Some("leveled"),
        SpellFormKind::Other => None,
    }
}

/// リスト一致判定（L583）。
/// 相手が呪文リストでなければ true（差異あり扱い）。
/// 両一覧とも、自分の全要素が相手に含まれ、かつ件数が一致すれば false。
pub fn spell_lists_differ(mine_first: &[Option<u32>], mine_second: &[Option<u32>], other: Option<(&[Option<u32>], &[Option<u32>])>) -> bool {
    let Some((of, os)) = other else { return true };
    let one_side = |mine: &[Option<u32>], other_side: &[Option<u32>]| -> bool {
        let mut matched = 0usize;
        for e in mine {
            let Some(v) = e else { continue };
            if !other_side.contains(&Some(*v)) {
                return true;
            }
            matched += 1;
        }
        let count = other_side.iter().filter(|x| x.is_some()).count();
        count != matched
    };
    if one_side(mine_first, of) {
        return true;
    }
    if one_side(mine_second, os) {
        return true;
    }
    false
}

/// 逆順読み込み（L585・核）。
/// 件数ぶんだけ後方から読み、引けたものだけを先頭追加する＝結果は読み順の逆になる。
pub fn load_reverse(ids_in_read_order: &[Option<u32>]) -> Vec<u32> {
    let mut out = Vec::new();
    for id in ids_in_read_order {
        if let Some(v) = id {
            out.insert(0, *v);
        }
    }
    out
}

/// リスト全消去の走査（L586・核）。
/// 先頭要素を後続へ詰めながら消す操作を、ID列の消費として表す。
pub fn drain_list(list: &mut Vec<u32>) -> Vec<u32> {
    let mut removed = Vec::new();
    while !list.is_empty() {
        removed.push(list.remove(0));
    }
    removed
}

/// 呪文リストの複製（L588）。
/// 元が呪文リスト型でなければ何もしない。あれば全消去後に両一覧を先頭追加で複製する。
pub fn copy_spell_list(source: Option<(&[u32], &[u32])>, spells: &mut Vec<u32>, leveled: &mut Vec<u32>) -> bool {
    let Some((s, l)) = source else { return false };
    spells.clear();
    leveled.clear();
    for v in s {
        spells.insert(0, *v);
    }
    for v in l {
        leveled.insert(0, *v);
    }
    true
}

/// 文字列所有者のクリア（L597）。
pub fn clear_text(text: &mut String) {
    text.clear();
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn save_ids_skip_flagged() {
        let first = vec![(0u32, 10u32), (0x20, 11), (0, 12)];
        let second = vec![(0x20u32, 20u32), (0, 21)];
        assert_eq!(spell_save_ids(&first, &second), vec![10, 12, 21]);
    }
    #[test]
    fn save_size_formula() {
        let a = vec![Some(1), None, Some(2)];
        let b = vec![Some(3)];
        assert_eq!(spell_save_size(0x10, true, &a, &b), 6 + 2 + 8 + 4);
        assert_eq!(spell_save_size(0x10, false, &a, &b), 2 + 8 + 4);
        assert_eq!(spell_save_size(0, true, &a, &b), 0);
    }
    #[test]
    fn write_plan_and_conditional_copy() {
        let a = vec![Some(1), None, Some(2)];
        let b = vec![Some(3)];
        assert_eq!(spell_save_write_plan(0x10, &a, &b), vec![1, 2, 3]);
        assert!(spell_save_write_plan(0, &a, &b).is_empty());
        let mut emitted = Vec::new();
        let mut counts = Vec::new();
        conditional_copy(0x10, &a, &b, |v| emitted.push(v), |c| counts.push(c));
        assert_eq!(emitted, vec![1, 2, 3]);
        assert_eq!(counts, vec![2, 1]);
    }
    #[test]
    fn add_unique_variants() {
        let mut l = vec![1u32];
        assert!(!add_unique(&mut l, None));
        assert!(!add_unique(&mut l, Some(1)));
        assert!(add_unique(&mut l, Some(2)));
        assert_eq!(l, vec![1, 2]);
        let mut l2 = Vec::new();
        assert!(!add_unique_leveled(&mut l2, Some(5), true));
        assert!(add_unique_leveled(&mut l2, Some(5), false));
    }
    #[test]
    fn add_spell_form_routes() {
        assert_eq!(add_spell_form(SpellFormKind::LeveledSpell, true), Some("spell"));
        assert_eq!(add_spell_form(SpellFormKind::LeveledSpell, false), Some("leveled"));
        assert_eq!(add_spell_form(SpellFormKind::Other, false), None);
    }
    #[test]
    fn lists_differ_cases() {
        let a = vec![Some(1), Some(2)];
        let b = vec![Some(3)];
        assert!(!spell_lists_differ(&a, &b, Some((&a, &b))));
        assert!(spell_lists_differ(&a, &b, None));
        let c = vec![Some(1)];
        assert!(spell_lists_differ(&a, &b, Some((&c, &b))));
    }
    #[test]
    fn load_reverse_and_copy() {
        assert_eq!(load_reverse(&[Some(1), None, Some(2), Some(3)]), vec![3, 2, 1]);
        let mut s = vec![9];
        let mut l = vec![8];
        assert!(copy_spell_list(Some((&[1, 2], &[3])), &mut s, &mut l));
        assert_eq!(s, vec![2, 1]);
        assert_eq!(l, vec![3]);
        assert!(!copy_spell_list(None, &mut s, &mut l));
    }
}

/// フォーム単位の保存リスト書込み計画（L552・部分）。
/// フラグのビット2が無ければ何も書かない。あれば 'BLOK' ヘッダを置き、
/// 有効エントリのIDと値を順に書き、最後に件数とヘッダ長を埋め戻す流れの
/// 件数計算を返す。
pub fn form_save_list_count(flags: u32, entries: &[Option<u32>]) -> Option<usize> {
    if flags & 4 == 0 {
        return None;
    }
    Some(entries.iter().filter(|x| x.is_some()).count())
}

/// 保存データからの呪文読み込み計画（L584・部分）。
/// フラグ 0x10 がある場合のみ読み、ID列を通常呪文とレベル呪文へ振り分ける。
pub fn loaded_spells_split(flags: u32, ids: &[(u32, bool)]) -> Vec<(u32, bool)> {
    if flags & 16 == 0 {
        return Vec::new();
    }
    ids.to_vec()
}
