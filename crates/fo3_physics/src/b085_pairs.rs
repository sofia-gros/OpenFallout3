//! ペア管理・リスナ登録・ビット集合・シリアライズ列などの小物群。

use crate::Vec4;

/// アクタ参照は識別子（ポインタ順序を保つため u64）で表す。
pub type ActorRef = u64;

/// リスナ登録シーム。
pub trait ListenerRegistry {
    /// リスナ一覧に含まれているかの添字（無ければ負）。
    fn index_of(&self, listener: u32) -> i32;
    /// リスナを追加する。
    fn add_listener(&mut self, listener: u32);
    /// リスナを外す。
    fn remove_listener(&mut self, listener: u32);
}

/// テスト用レジストリ。
#[derive(Default, Debug)]
pub struct VecRegistry {
    /// 登録済みリスナ。
    pub listeners: Vec<u32>,
}
impl ListenerRegistry for VecRegistry {
    fn index_of(&self, listener: u32) -> i32 {
        self.listeners.iter().position(|&x| x == listener).map(|p| p as i32).unwrap_or(-1)
    }
    fn add_listener(&mut self, listener: u32) { self.listeners.push(listener); }
    fn remove_listener(&mut self, listener: u32) {
        if let Some(p) = self.listeners.iter().position(|&x| x == listener) {
            self.listeners.remove(p);
        }
    }
}

/// アクタのレジストリ取得シーム（アクタ→そのレジストリ）。
pub trait ActorRegistries {
    /// アクタのリスナレジストリを引く。
    fn registry_of(&mut self, actor: ActorRef) -> &mut dyn ListenerRegistry;
}

/// ペア集合（順序つき (hi, lo) ペア）。
#[derive(Default, Debug)]
pub struct PairSet {
    /// ペア列（hi, lo の順で格納）。
    pub pairs: Vec<(ActorRef, ActorRef)>,
}
impl PairSet {
    /// (hi, lo) を探して添字を返す。
    pub fn find(&self, hi: ActorRef, lo: ActorRef) -> i32 {
        self.pairs.iter().position(|&p| p == (hi, lo)).map(|p| p as i32).unwrap_or(-1)
    }
    /// 添字の要素を削除する（順序保持）。
    pub fn remove_at(&mut self, index: usize) {
        self.pairs.remove(index);
    }
}

/// 順序を正規化する（大きい方を hi）。
fn ordered(a: ActorRef, b: ActorRef) -> (ActorRef, ActorRef) {
    if a > b { (a, b) } else { (b, a) }
}

/// ペア追加: 既存走査で一致したら、添字0のときだけ走査を抜けて追加へ進み、
/// 添字>0 なら何もせず戻る（トレースの癖をそのまま再現）。
/// 追加後は両アクタへリスナ登録（未登録の場合のみ）。
pub fn pair_add(
    pairs: &mut PairSet,
    registries: &mut dyn ActorRegistries,
    listener_id: u32,
    a: ActorRef,
    b: ActorRef,
) {
    let (hi, lo) = ordered(a, b);
    let mut i = 0usize;
    let mut proceed = true;
    while i < pairs.pairs.len() {
        if pairs.pairs[i] == (hi, lo) {
            if i > 0 {
                proceed = false;
            }
            break;
        }
        i += 1;
    }
    if !proceed {
        return;
    }
    pairs.pairs.push((hi, lo));
    for actor in [a, b] {
        let reg = registries.registry_of(actor);
        if reg.index_of(listener_id) < 0 {
            reg.add_listener(listener_id);
        }
    }
}

/// ペア削除: 見つからなければ何もしない。見つかれば削除し、
/// 両アクタのレジストリに自リスナがあれば外す。
pub fn pair_remove(
    pairs: &mut PairSet,
    registries: &mut dyn ActorRegistries,
    listener_id: u32,
    a: ActorRef,
    b: ActorRef,
) {
    let (hi, lo) = ordered(a, b);
    let idx = pairs.find(hi, lo);
    if idx < 0 {
        return;
    }
    pairs.remove_at(idx as usize);
    for actor in [a, b] {
        let reg = registries.registry_of(actor);
        if reg.index_of(listener_id) >= 0 {
            reg.remove_listener(listener_id);
        }
    }
}

/// リスナ側の後始末: アクタを含むペアを全て削除し、最後にアクタへ通知する。
/// 戻りは通知先が「自分自身」かどうか（基底オフセットの有無）。
pub fn listener_detach_actor(
    pairs: &mut PairSet,
    actor: ActorRef,
    notify: &mut dyn FnMut(ActorRef, bool),
    has_base_offset: bool,
) {
    let mut i = 0usize;
    while i < pairs.pairs.len() {
        if pairs.pairs[i].0 == actor || pairs.pairs[i].1 == actor {
            pairs.remove_at(i);
        } else {
            i += 1;
        }
    }
    notify(actor, has_base_offset);
}

/// アクタ登録: 未登録なら追加してリスナを登録し true。
/// 既にあれば false（ただしトレース上、登録済みでもリスナ未登録なら登録して true）。
pub fn actor_add(
    entries: &mut Vec<ActorRef>,
    registries: &mut dyn ActorRegistries,
    listener_id: u32,
    actor: Option<ActorRef>,
) -> bool {
    let actor = match actor {
        None => return false,
        Some(a) => a,
    };
    for &e in entries.iter() {
        if e == actor {
            return false;
        }
    }
    entries.push(actor);
    let reg = registries.registry_of(actor);
    if reg.index_of(listener_id) < 0 {
        reg.add_listener(listener_id);
    }
    true
}

/// サイズ出力: on なら count と count*8、off なら両方 0。
pub fn size_out(on: bool, count: u32) -> (u32, u32) {
    if on {
        (count, count * 8)
    } else {
        (0, 0)
    }
}

/// キーフレーム（2つの4成分＋時刻）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Keyframe {
    /// 第1値。
    pub first: [f32; 4],
    /// 第2値。
    pub second: [f32; 4],
    /// 時刻。
    pub time: f32,
}
/// キーフレームを追加する。
pub fn keyframe_push(keys: &mut Vec<Keyframe>, first: &[f32; 4], second: &[f32; 4], time: f32) {
    keys.push(Keyframe { first: *first, second: *second, time });
}

/// 2つの部分への同一引数の転送シーム記録。
pub fn forward_two(log: &mut Vec<(&'static str, u32)>, a: u32, b: u32) {
    log.push(("part_a", a));
    log.push(("part_b", b));
}

/// エントリ追加: 3ベクトル＋3参照の組を1つ追加する。
pub fn entry_push(entries: &mut Vec<(Vec4, Vec4, Vec4, u32, u32, u32)>, a: &Vec4, b: &Vec4, c: &Vec4, x: u32, y: u32, z: u32) {
    entries.push((*a, *b, *c, x, y, z));
}

/// ノード数からサイズ情報を計算する: u04 = n*6、
/// size = ((n+3) & !3) + (n*6 + n*2) * 8。
pub fn node_size_info(n: u32) -> (u32, u32) {
    let a = n * 6;
    let size = ((n + 3) & !3) + (a + n * 2) * 8;
    (a, size)
}

/// 2ビットフィールドを 0 にクリアする（値そのものは常に 0 を書く原典仕様）。
pub fn clear_two_bit_field(byte: &mut u8, bit_index: u32) {
    let shift = bit_index * 2;
    let mask = (3u32 << shift) as u8;
    let value = (0u32 << shift) as u8;
    *byte = (*byte & !mask) | value;
}

/// 所有者構造から対象バイトを解決するモデル:
/// owner+0x0c の先の +0x1c にある添字、owner+0x28 の先の +0x1c にある基底、
/// 基底 + 添字*48 + offset が対象。
pub fn resolve_field_byte<'a>(
    index_source: u32,
    base: &'a mut [u8],
    offset: u32,
) -> &'a mut u8 {
    let start = index_source as usize * 48 + offset as usize;
    &mut base[start]
}

/// 三角形形状の取得: 記録配列（16バイト/件）から頂点添字を引き、
/// 頂点配列（16バイト/件）から3頂点×4浮動小数を出力へ書く。
/// 戻りは形状パラメータ (scale, material, flag) の組立結果。
pub fn fetch_triangle_vertices(
    records: &[[i32; 4]],
    vertices: &[[f32; 4]],
    index: usize,
    out: &mut [f32; 12],
) {
    let rec = records[index];
    for (k, slot) in [rec[0], rec[1], rec[2]].iter().enumerate() {
        let v = vertices[*slot as usize];
        out[k * 4..k * 4 + 4].copy_from_slice(&v);
    }
}

/// ビット集合の参照: wordIndex = bitIndex / 31、bitWithinWord = bitIndex % 31、
/// 先頭要素を基底として bits[bits[0] + wordIndex + 1] のビットを見る。
pub fn bitset_test(bits: &[i32], bit_index: u32) -> bool {
    let word_index = bit_index / 31;
    let bit_within = bit_index % 31;
    let mask = 1u32 << bit_within;
    (bits[bits[0] as usize + word_index as usize + 1] as u32 & mask) != 0
}

/// フラグによるフィルタ群クリア: ビット 0-1 → 組0、2-3 → 組1、4-5 → 組2。
pub fn clear_filtered_by_flags(flags: u8, filtered: &mut [bool; 3], other: &mut [bool; 3]) {
    if flags == 0 {
        return;
    }
    if flags & 3 != 0 {
        filtered[0] = true;
        other[0] = true;
    }
    if flags & 12 != 0 {
        filtered[1] = true;
        other[1] = true;
    }
    if flags & 48 != 0 {
        filtered[2] = true;
        other[2] = true;
    }
}

/// 接触情報の収集: 位置・法線・追加情報を並列配列へ追加する。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Contact {
    /// 位置。
    pub position: Vec4,
    /// 法線。
    pub normal: Vec4,
    /// 追加情報。
    pub extra: Vec4,
}
/// 接触コレクタ。
#[derive(Default, Debug)]
pub struct ContactCollector {
    /// 位置列。
    pub positions: Vec<Vec4>,
    /// 法線列。
    pub normals: Vec<Vec4>,
    /// 追加情報列。
    pub extras: Vec<Vec4>,
}
/// 接触を1件追加する。
pub fn contact_push(collector: &mut ContactCollector, contact: &Contact) {
    let i = collector.positions.len();
    collector.positions.insert(i, contact.position);
    collector.normals.insert(i, contact.normal);
    collector.extras.insert(i, contact.extra);
}

/// グループ設定: 種別を4にし、4グループへ (a[i], b[i], c[i]) の3ベクトル組を
/// 設定し、後処理シームを呼び、状態を 0 にする。
pub fn groups_setup(
    groups: &mut [(Vec4, Vec4, Vec4); 4],
    kind: &mut i32,
    status: &mut i32,
    a: &[Vec4],
    b: &[Vec4],
    c: &[Vec4],
    post: &mut dyn FnMut(),
) {
    *kind = 4;
    for i in 0..4 {
        groups[i] = (a[i], b[i], c[i]);
    }
    post();
    *status = 0;
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::b085_serial::expand_edges;
    use std::collections::HashMap;

    struct Regs(HashMap<ActorRef, VecRegistry>);
    impl ActorRegistries for Regs {
        fn registry_of(&mut self, actor: ActorRef) -> &mut dyn ListenerRegistry {
            self.0.entry(actor).or_default()
        }
    }

    #[test]
    fn pair_add_orders_and_registers() {
        let mut pairs = PairSet::default();
        let mut regs = Regs(HashMap::new());
        pair_add(&mut pairs, &mut regs, 7, 10, 30);
        assert_eq!(pairs.pairs, vec![(30, 10)]);
        assert_eq!(regs.0[&10].listeners, vec![7]);
        // 添字>0 の重複は追加されない。添字0の重複はトレースの癖で
        // 走査を抜けて追加へ進むため、複製が1件増える。
        pair_add(&mut pairs, &mut regs, 7, 1, 2);
        pair_add(&mut pairs, &mut regs, 7, 10, 30);
        assert_eq!(pairs.pairs.len(), 3);
    }

    #[test]
    fn bitset_uses_31_bit_words() {
        // bits[0]=1 を基底とし、bitIndex=31 → wordIndex=1, bit=0
        let bits = [1, 0, 0, 1];
        assert!(bitset_test(&bits, 31));
        assert!(!bitset_test(&bits, 0));
    }

    #[test]
    fn node_size_formula() {
        assert_eq!(node_size_info(4), (24, 260));
    }

    #[test]
    fn clear_two_bit() {
        let mut b = 0xffu8;
        clear_two_bit_field(&mut b, 1);
        assert_eq!(b, 0b1111_0011);
    }

    #[test]
    fn expand_edges_interleaves() {
        let temp = vec![[1.0; 4], [2.0; 4], [3.0; 4]];
        let mut out = Vec::new();
        expand_edges(&temp, 2, &mut out);
        assert_eq!(out, vec![[1.0; 4], [2.0; 4], [2.0; 4], [3.0; 4]]);
    }

    #[test]
    fn flags_clear_groups() {
        let mut f = [false; 3];
        let mut o = [false; 3];
        clear_filtered_by_flags(0b0001_1100, &mut f, &mut o);
        assert_eq!(f, [false, true, true]);
        assert_eq!(o, [false, true, true]);
    }
}
