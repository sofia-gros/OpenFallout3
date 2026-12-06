//! 比較・相違判定系の行。「違う = true」が大半の約束。

/// 00401500: 相手が錬金項目でなければ true。データがバイト一致すれば false、それ以外 true。
pub fn r00401500_magic_differs(other_data: Option<&[u8]>, own_data: &[u8]) -> bool {
    let Some(d) = other_data else { return true };
    d != own_data
}
/// 004015d0: 相手が錬金項目なら、そのデータを自分のデータへコピーする。
pub fn r004015d0_magic_copy(other_data: Option<&[u8]>, own_data: &mut [u8]) {
    if let Some(d) = other_data {
        let n = d.len().min(own_data.len());
        own_data[..n].copy_from_slice(&d[..n]);
    }
}

/// 004028b0: 記録/3つの部分/状態/派生値のいずれかが違えば different。
/// その上でリスト比較シーム: 自リストあり→シーム結果を返す。自リストなしで相手あり→true。
pub fn r004028b0_item_differs(
    fields_differ: bool, own_has_list: bool, other_has_list: bool,
    list_differs: &mut dyn FnMut() -> bool,
) -> bool {
    let different = fields_differ;
    if own_has_list {
        if list_differs() { return true; }
    } else if other_has_list {
        return true;
    }
    different
}

/// 004032c0: 件数が違えば true。先頭が空でなければ各項目を順に比較し違いがあれば true。
pub fn r004032c0_list_differs(a: &[u32], b: &[u32], item_differs: &mut dyn FnMut(u32, u32) -> bool) -> bool {
    if a.len() != b.len() { return true; }
    if !a.is_empty() {
        for i in 0..a.len() {
            // 正典は「両方ある場合だけ」項目比較を行う
            if item_differs(a[i], b[i]) { return true; }
        }
    }
    false
}

/// 00404880 (部分): 相手が効果設定でないか基底比較シームが真なら true。
/// 以後の多数フィールド比較はフィールド列の不一致シームで着地。
pub fn r00404880_effect_differs(is_effect: bool, base_differs: bool, fields_differ: bool) -> bool {
    if !is_effect || base_differs { return true; }
    fields_differ
}

/// 00405570 (部分): 相手が物体でなければ false。種別分岐の本体はシーム。
pub fn r00405570_accepts(is_object: bool, seam: &mut dyn FnMut() -> bool) -> bool {
    if !is_object { return false; }
    seam()
}

/// 00407590: 相手が同種でなければ true。3 段の比較シームのいずれかが真なら true。
pub fn r00407590_form_differs(is_same_kind: bool, cmp1: bool, cmp2: bool, effects_differ: bool) -> bool {
    if !is_same_kind { return true; }
    if cmp1 { return true; }
    if cmp2 { return true; }
    if effects_differ { return true; }
    false
}
/// 00407870: 00407590 と同形 (基底比較→値比較→効果リスト比較)。
pub fn r00407870_object_differs(is_same_kind: bool, base_differs: bool, value_differs: bool, effects_differ: bool) -> bool {
    if !is_same_kind { return true; }
    if base_differs { return true; }
    if value_differs { return true; }
    if effects_differ { return true; }
    false
}

/// 00408b50: 相手が呪文でない/種別違い/unk20/unk24/unk28(バイト) のいずれかが違えば true。
pub fn r00408b50_spell_differs(
    is_spell: bool, type_same: bool, unk20_a: i32, unk20_b: i32,
    unk24_a: i32, unk24_b: i32, unk28_a: u8, unk28_b: u8,
) -> bool {
    if !is_spell || !type_same || unk20_a != unk20_b || unk24_a != unk24_b || unk28_a != unk28_b { return true; }
    false
}

/// 004093b0: 相手が同種でなければ true。基底比較が真なら true。
/// 両方 data あり→data 比較シーム。片方だけあり→true。両方なし→false。
pub fn r004093b0_swap_differs(
    is_same_kind: bool, base_differs: bool,
    own_data: Option<u32>, other_data: Option<u32>,
    data_differs: &mut dyn FnMut(u32, u32) -> bool,
) -> bool {
    if !is_same_kind { return true; }
    if base_differs { return true; }
    match (own_data, other_data) {
        (Some(a), Some(b)) => data_differs(a, b),
        (None, None) => false,
        _ => true,
    }
}

/// 00409f60: 両方 unk0c なし→false。両方あり→内部比較シームの結果。片方だけ→true。
pub fn r00409f60_differs(own: Option<u32>, other: Option<u32>, inner: &mut dyn FnMut(u32, u32) -> bool) -> bool {
    match (own, other) {
        (None, None) => false,
        (Some(a), Some(b)) => inner(a, b),
        _ => true,
    }
}

/// 0041d2a0: 相手が同種でなければ true (戻りは unsigned char 相当の bool)。
/// 基底比較が真なら true。そうでなければ count の不一致。
pub fn r0041d2a0_count_differs(is_same_kind: bool, base_differs: bool, own_count: u32, other_count: u32) -> bool {
    if !is_same_kind { return true; }
    if base_differs { return true; }
    own_count != other_count
}

/// 0041d2f0 (部分): 追加データ比較の本体はシーム。
pub fn r0041d2f0_extra_differs(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 0041db40 (部分):  ragdoll データ比較の本体はシーム。
pub fn r0041db40_ragdoll_differs(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 0041e0b0 (部分): 最終シーケンス比較の本体はシーム。
pub fn r0041e0b0_sequence_differs(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 0041e260 (部分): マルチバウンド比較の本体はシーム。
pub fn r0041e260_multibound_differs(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 0041ea30 (部分): 追加データ比較 (char 戻り) の本体はシーム。
pub fn r0041ea30_extra_differs(seam: &mut dyn FnMut() -> i8) -> i8 { seam() }
/// 0041f480 (部分): 水面参照リスト比較の本体はシーム。
pub fn r0041f480_litwater_differs(seam: &mut dyn FnMut() -> bool) -> bool { seam() }

/// 0041ce80 (部分): ロック追加データ比較。本体はシーム (ID 変換ヘルパーを含む)。
pub fn r0041ce80_lock_differs(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 0041cf50 (部分): テレポート追加データ比較の本体はシーム。
pub fn r0041cf50_teleport_differs(seam: &mut dyn FnMut() -> bool) -> bool { seam() }
/// 0041cfd0 (部分): 値に対する真偽判定の本体はシーム。
pub fn r0041cfd0_test(value: i32, seam: &mut dyn FnMut(i32) -> bool) -> bool { seam(value) }

/// 0041dd20: 変換シームの結果がなければ 1。unk0C が違えば 1。そうでなければ unk10 の不一致を返す。
pub fn r0041dd20_compare(param: i32, own_0c: u32, own_10: u32, cast: &mut dyn FnMut(i32) -> Option<(u32, u32)>) -> u8 {
    let Some((r_0c, r_10)) = cast(param) else { return 1 };
    if r_0c != own_0c { return 1; }
    (r_10 != own_10) as u8
}

/// 0041f220: 変換結果がなければ 1。両リストの非空要素数が違えば 1。
/// 以後、正典の走査順 (末尾の空要素で打ち切り) で各要素を引いて 8 バイト比較し、
/// 欠落/不一致で 1。最後に unk14 の不一致を返す。
pub fn r0041f220_list_compare(
    param: i32,
    own: &[Option<[u8; 8]>],
    other: Option<(&[Option<[u8; 8]>], u32)>,
    own_unk14: u32,
    find: &mut dyn FnMut(&[u8; 8]) -> Option<[u8; 8]>,
) -> u8 {
    let Some((other_list, other_unk14)) = other else { return 1 };
    let _ = param;
    let count = |l: &[Option<[u8; 8]>]| l.iter().filter(|e| e.is_some()).count();
    if count(own) != count(other_list) { return 1; }
    for (i, e) in own.iter().enumerate() {
        let next_is_none = own.get(i + 1).map(|n| n.is_none()).unwrap_or(true);
        match e {
            None if next_is_none => break,
            None => continue,
            Some(v) => {
                match find(v) {
                    None => return 1,
                    Some(f) => if f != *v { return 1; },
                }
            }
        }
    }
    (own_unk14 != other_unk14) as u8
}

/// 0041f3a0: 変換結果がなければ 1。非空要素数が違えば 1。
/// 相手リストを辿り (末尾の空要素なら 0 で終了)、各要素が自リストに無ければ 1。全てあれば 0。
pub fn r0041f3a0_list_compare(
    own: &[Option<u32>], other: Option<&[Option<u32>]>,
) -> u8 {
    let Some(other_list) = other else { return 1 };
    let count = |l: &[Option<u32>]| l.iter().filter(|e| e.is_some()).count();
    if count(own) != count(other_list) { return 1; }
    for (i, e) in other_list.iter().enumerate() {
        let next_is_none = other_list.get(i + 1).map(|n| n.is_none()).unwrap_or(true);
        if e.is_none() && next_is_none { return 0; }
        if let Some(v) = e {
            if !own.contains(&Some(*v)) { return 1; }
        }
    }
    0
}

#[derive(Debug, PartialEq)]
pub struct CheckActor { pub blocked: bool, pub flags: u32, pub special: bool, pub state: i32, pub probe: bool, pub enabled: bool }
/// 0041fb90: 相手があり ID が同じなら true (ID はそのまま)。
/// そうでなければ ID で actor を引き、blocked でなく flags&0x820 が無く、
/// (!special || (state!=5 && state!=3 && (!probe || enabled))) なら false。
/// それ以外は id=0 にして true。
pub fn r0041fb90_check(id: &mut u32, other_id: Option<u32>, actor: Option<&CheckActor>) -> bool {
    if let Some(o) = other_id { if o == *id { return true; } }
    if let Some(a) = actor {
        if !a.blocked && (a.flags & 0x820) == 0 {
            if !a.special || (a.state != 5 && a.state != 3 && (!a.probe || a.enabled)) {
                return false;
            }
        }
    }
    *id = 0;
    true
}

/// 00407b80 (部分): 両方あり、両方二足スタンドインの場合のフォーム比較本体はシーム。
pub fn r00407b80_biped_same(a: Option<bool>, b: Option<bool>, seam: &mut dyn FnMut() -> bool) -> bool {
    match (a, b) {
        (Some(true), Some(true)) => seam(),
        (Some(_), Some(_)) => false,
        _ => false,
    }
}
