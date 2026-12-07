//! B080 描画コマンド・状態系: 配列リセット追加、コマンド振り分け、描画リスト送出、
//! テーブル検索、項目書込み等。中核の条件評価・反復・代入順序はトレース通り。
//! レンダラ/ロック等の外部作用は名前つきシーム (トレイト) として明示する。

use crate::b080_core::Vec4;

/// 識別子付き項目 (first, second, id)。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct IdItem {
    /// 第1値。
    pub first: u16,
    /// 第2値。
    pub second: u16,
    /// 識別子。
    pub id: u16,
}

/// 容量フラグ付き項目配列。
#[derive(Clone, Debug, Default)]
pub struct IdArray {
    /// 要素。
    pub data: Vec<IdItem>,
    /// 容量とフラグ (下位30ビットが容量)。
    pub capacity_and_flags: u32,
    /// 成長要求の記録 (シーム: 割当て呼び出しの引数)。
    pub grow_requests: Vec<u32>,
}
impl IdArray {
    /// 容量。
    pub fn capacity(&self) -> u32 { self.capacity_and_flags & 0x3fff_ffff }
}

/// 状態をリセットして1項目だけを入れる (G032:3)。
///
/// size を 0 に戻し、容量不足なら要素サイズ 8 で成長させてから末尾へ書く。
pub fn reset_and_push_single(array: &mut IdArray, value: u16) {
    let item = IdItem { first: 0, second: 0, id: value };
    // トレース上 size=0 の代入は item 構築の後、成長判定の前。
    let mut size = 0usize;
    if size as u32 == array.capacity() {
        array.grow_requests.push(8);
        if (array.data.len() as u32) < array.capacity() { array.data.resize(array.capacity() as usize, IdItem::default()); }
    }
    if array.data.len() <= size { array.data.push(item); } else { array.data[size] = item; }
    size += 1;
    array.data.truncate(size);
}

/// 2要素エントリ (値, フラグ1, フラグ2)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Entry2 {
    /// 値。
    pub value: u16,
    /// フラグ1。
    pub flag1: u8,
    /// フラグ2。
    pub flag2: u8,
}

/// 配列を空にして (a,1,1) と (b,0,0) を順に push する (G032:4)。
pub fn fill_two_entries(array: &mut Vec<Entry2>, a: u16, b: u16) {
    array.clear();
    array.push(Entry2 { value: a, flag1: 1, flag2: 1 });
    array.push(Entry2 { value: b, flag1: 0, flag2: 0 });
}

/// 三角形分割器の辺。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TriEdge {
    /// 頂点添字。
    pub vertex: i32,
    /// 添字1。
    pub a: i32,
    /// 添字2。
    pub b: i32,
}

/// 三角形を辺6本に展開する。退化時は最長辺で分割する (G032:5)。
///
/// `split` は退化分割のシーム (引数は頂点ペア)。
pub fn triangulate_triangle(
    verts: &[Vec4; 256],
    edges: &mut Vec<TriEdge>,
    a: i32, b: i32, c: i32,
    split: &mut dyn FnMut(i32, i32),
) {
    edges.clear();
    let mut e0 = verts[b as usize]; e0 = e0.sub4(&verts[a as usize]);
    let l0 = e0.length_squared4();
    let mut e1 = verts[c as usize]; e1 = e1.sub4(&verts[b as usize]);
    let l1 = e1.length_squared4();
    let mut e2 = verts[a as usize]; e2 = e2.sub4(&verts[c as usize]);
    let l2 = e2.length_squared4();
    e0 = e0.normalize3();
    e1 = e1.normalize3();
    let d = e1.sub4(&e0);
    if d.length_squared3() < 1e-6 {
        let m = l0.max(l1.max(l2));
        if m == l0 { split(a, b); return; }
        if m == l1 { split(b, c); return; }
        if m == l2 { split(c, a); }
        return;
    }
    for e in [TriEdge{vertex:a,a:1,b:2}, TriEdge{vertex:b,a:0,b:5}, TriEdge{vertex:b,a:3,b:4},
              TriEdge{vertex:c,a:2,b:1}, TriEdge{vertex:c,a:5,b:0}, TriEdge{vertex:a,a:4,b:3}] {
        edges.push(e);
    }
}

/// コマンドストリーム (シーム)。
pub trait CommandStream {
    /// 8ビット読む。
    fn read8u(&mut self) -> u8;
    /// 64ビット読む。
    fn read64u(&mut self) -> u64;
    /// 正常か。
    fn is_ok(&self) -> bool;
    /// 4成分値を読む (0xb0/0xb1 用)。
    fn read_quad(&mut self) -> [f32; 4];
}

/// コマンド処理 (シーム)。戻り値 0 = 見つかった。
pub trait CommandProcess {
    /// コマンドを実行する。
    fn execute(&mut self, command: u8);
}

/// コマンドを 0xf0 まで読み続けて振り分ける (G032:24)。常時 true を返す。
///
/// `try_execute` はコマンド表引き+実行のシーム (見つかれば true)。
pub fn route_commands(
    stream: &mut dyn CommandStream,
    try_execute: &mut dyn FnMut(u8) -> bool,
    unknown_log: &mut Vec<u8>,
) -> bool {
    loop {
        let command = stream.read8u();
        if command != 0xf0 {
            if try_execute(command) {
                // 実行済み。
            } else {
                    let mut _quad = [0.0f32; 4];
                    if command == 0xb0 {
                        _quad = stream.read_quad();
                        let _id = stream.read64u();
                    } else if command == 0xb1 {
                        _quad = stream.read_quad();
                    }
                    unknown_log.push(command);
            }
        }
        if !(stream.is_ok() && command != 0xf0) { break; }
    }
    true
}

/// レンダラ送出シーム。
pub trait RendererSink {
    /// 値1つを送る。
    fn emit_value(&mut self, v: i32);
    /// 項目1つを送る。
    fn emit_item(&mut self, v: i32);
    /// 種別値を送る。
    fn emit_typed(&mut self, v: i32, extra: i32);
    /// 浮動小数を送る。
    fn emit_float(&mut self, v: f32);
    /// モードを送る。
    fn emit_mode(&mut self, v: i32);
    /// 応答値を参照する (0 でないか判定される)。
    fn response(&mut self) -> i32;
}

/// ロックのシーム (取得と解放時の -1 代入を記録する)。
#[derive(Clone, Debug, Default)]
pub struct LockSeam {
    /// 取得回数。
    pub entered: u32,
    /// 準備呼び出し回数。
    pub prepared: u32,
    /// 解放時の第1フィールド。
    pub field_a: i32,
    /// 解放時の第2フィールド。
    pub field_b: i32,
    /// 解放回数。
    pub left: u32,
}
impl LockSeam {
    /// 取得する。
    pub fn enter(&mut self) { self.entered += 1; }
    /// 準備呼び出し (送出前の Prep) を記録する。
    pub fn prep(&mut self) { self.prepared += 1; }
    /// 2フィールドへ -1 を書いて解放する。
    pub fn leave(&mut self) { self.field_a = -1; self.field_b = -1; self.left += 1; }
}

/// 整数配列をそのまま送出する (G032:25)。
pub fn emit_int_array(lock: &mut LockSeam, renderer: &mut dyn RendererSink, data: &[i32]) {
    lock.enter();
    renderer.emit_value(data.len() as i32);
    for v in data { renderer.emit_item(*v); }
    lock.leave();
}

/// 現在コマンド番号のシーム。
pub fn current_command_base() -> i32 { 0 }

/// 描画パート送出 (G032:26)。戻り値は応答なし判定の否定。
pub fn emit_part(
    lock: &mut LockSeam, renderer: Option<&mut dyn RendererSink>, base: i32,
    a: i32, b: i32, c: i32, d: i32, owner_emit: &mut dyn FnMut(&mut dyn RendererSink, i32),
) -> bool {
    lock.enter();
    let ok = if let Some(r) = renderer {
        let k = a;
        r.emit_value(base + 0x29);
        r.emit_mode(1);
        owner_emit(r, k);
        r.emit_value(b);
        r.emit_typed(c, 0);
        r.emit_value(d);
        r.response() != 0
    } else { false };
    lock.leave();
    !ok
}

/// 描画パート送出その2 (G032:27、種別6・浮動小数あり)。
pub fn emit_part_variant(
    lock: &mut LockSeam, renderer: Option<&mut dyn RendererSink>, base: i32,
    value1: i32, value2: i32, value3: i32, owner_emit: &mut dyn FnMut(&mut dyn RendererSink, i32),
) -> bool {
    lock.enter();
    let ok = if let Some(r) = renderer {
        let k = value1;
        r.emit_value(base + 9);
        r.emit_mode(6);
        owner_emit(r, k);
        r.emit_float(value2 as f32);
        r.emit_value(value3);
        r.response() != 0
    } else { false };
    lock.leave();
    !ok
}

/// 三角形帯ハンドラ (シーム)。
pub trait StripHandler {
    /// 種別値を送る。
    fn a(&mut self, v: i32);
    /// 個数を送る。
    fn b(&mut self, v: i32);
    /// 点を送る。
    fn p(&mut self, v: &Vec4);
    /// 末尾値を送る。
    fn c(&mut self, v: i32);
    /// 応答を参照する。
    fn q(&mut self) -> i32;
}

/// 三角形帯を送出する (G032:31)。戻り値は応答なし判定の否定。
pub fn emit_triangle_strip(
    lock: &mut LockSeam, handler: Option<&mut dyn StripHandler>,
    a: &Vec4, b: &Vec4, c: &Vec4, d: i32, e: i32,
) -> bool {
    lock.prep();
    let pl = [*a, *b, *c, *a];
    let ok = if let Some(h) = handler {
        for i in 0..3 {
            h.a(0x21);
            h.b(8);
            h.p(&pl[i]);
            h.p(&pl[i + 1]);
            h.a(d);
            h.c(e);
        }
        h.q() != 0
    } else { false };
    lock.leave();
    !ok
}

/// キー対テーブル。
#[derive(Clone, Debug, Default)]
pub struct KeyPairTable {
    /// 対 (大キー, 小キー)。
    pub pairs: Vec<(u32, u32)>,
}

/// 対が存在しないことを結果へ書く (G032:134)。
///
/// キーは参照値+オフセットで作り、大きい方を先に揃えて線形探索する。
pub fn pair_not_found(table: &KeyPairTable, first_ref: usize, first_off: i32, second_ref: usize, second_off: i32) -> bool {
    let first_key = (first_ref as i64 + first_off as i64) as u32;
    let second_key = (second_ref as i64 + second_off as i64) as u32;
    let (high, low) = if first_key > second_key { (first_key, second_key) } else { (second_key, first_key) };
    let mut index: i32 = -1;
    for (i, p) in table.pairs.iter().enumerate() {
        if p.0 == high && p.1 == low { index = i as i32; break; }
    }
    index < 0
}

/// 単位行列を初期化して引数をシームへ渡す (G032:147)。
pub fn init_identity_object(matrix: &mut [f32; 16], arg: i32, seam: &mut dyn FnMut(i32)) {
    *matrix = [0.0; 16];
    matrix[0] = 1.0;
    matrix[5] = 1.0;
    matrix[10] = 1.0;
    seam(arg);
}

/// 項目群へ値を計算して書き、dirty を立てる (G032:160)。
///
/// 計算シームへ渡すのは (添字, value, enabled) で、enabled は mode_value != 5。
/// mode は mode_value の下位バイト。
pub fn update_entries(values: &mut [i32], value: i32, mode_value: i32, compute: &dyn Fn(usize, i32, bool) -> i32) -> u8 {
    let mode = mode_value as u8;
    for i in 0..values.len() {
        let enabled = mode_value != 5;
        values[i] = compute(i, value, enabled);
    }
    let _ = mode;
    1
}

/// 参照カウント付きスロット集合の破棄中核 (G032:169・部分)。
///
/// 各スロットについて検索ヒット時のみ除去シームを呼ぶ。仮想関数表の
/// 再代入とメモリ解放はシームとして残す。
pub fn destroy_slots(slots: &[i32], find: &dyn Fn(i32) -> i32, remove: &mut dyn FnMut(i32), capacity_and_flags: u32, freed: &mut bool) {
    for (i, s) in slots.iter().enumerate() {
        let _offset = i * 4;
        if find(*s) >= 0 { remove(*s); }
    }
    if capacity_and_flags & 0x8000_0000 == 0 { *freed = true; }
}

/// バイト列/ワード列への書込み (G032:194)。
pub fn write_entry_keys(bytes: &mut Vec<u8>, words: &mut Vec<u16>, keys: &[u16]) {
    bytes.push(keys.len() as u8);
    for k in keys { words.push(*k); }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn reset_push() {
        let mut a = IdArray { capacity_and_flags: 0, ..Default::default() };
        reset_and_push_single(&mut a, 7);
        assert_eq!(a.data.len(), 1);
        assert_eq!(a.data[0], IdItem { first: 0, second: 0, id: 7 });
        assert_eq!(a.grow_requests, vec![8]);
    }
    #[test]
    fn fill_two() {
        let mut v = vec![Entry2{value:9,flag1:9,flag2:9}];
        fill_two_entries(&mut v, 3, 4);
        assert_eq!(v, vec![Entry2{value:3,flag1:1,flag2:1}, Entry2{value:4,flag1:0,flag2:0}]);
    }
    #[test]
    fn pair_search() {
        let t = KeyPairTable { pairs: vec![(10, 2)] };
        assert!(!pair_not_found(&t, 8, 2, 0, 2));
        assert!(pair_not_found(&t, 1, 0, 0, 0));
    }
    #[test]
    fn write_keys() {
        let (mut b, mut w) = (Vec::new(), Vec::new());
        write_entry_keys(&mut b, &mut w, &[5, 6]);
        assert_eq!(b, vec![2u8]); assert_eq!(w, vec![5u16, 6]);
    }
}
