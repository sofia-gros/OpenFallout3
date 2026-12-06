//! 一覧の再採番系と、挿入＋再採番の2呼び出しラッパ群。

use crate::seam::TileProps;

/// 再採番 A 系の項目: hidden フラグとタイルを持つ。
pub struct RenItem<T: TileProps> {
    pub hidden: bool,
    pub tile: T,
}

/// 再採番 A 系の所有者状態。
pub struct RenOwner<T: TileProps> {
    pub total: f32,
    pub count: i32,
    /// ノード列。各ノードの data 有無を Option で表す（None で走査停止）。
    pub nodes: Vec<Option<RenItem<T>>>,
}

/// 再採番 A 系の共通本体。set_as_float は特性 0xfac へ (float)index で書くか index のまま書くか
/// （トレース表記の差。値の変換結果は同一）。
/// after1/after2: 走査後に呼ぶ兄弟関数シーム。
fn renumber_a<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut RenOwner<T>,
    refresh: &mut dyn FnMut(&mut T),
    after1: &mut A1,
    after2: &mut A2,
) {
    o.total = 0.0;
    o.count = 0;
    let mut i = 0;
    while i < o.nodes.len() {
        let item = match &mut o.nodes[i] {
            Some(it) => it,
            None => break,
        };
        if !item.hidden {
            let index = o.count;
            o.count += 1;
            item.tile.set_f32(0xfac, index as f32, true);
            refresh(&mut item.tile);
        }
        i += 1;
    }
    after1();
    after2();
}

/// VA 0062a0e0: 再採番し、00629fc0 と 00629d90 を呼ぶ。
pub fn renumber_a0e0<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut RenOwner<T>, refresh: &mut dyn FnMut(&mut T), after1: &mut A1, after2: &mut A2,
) {
    renumber_a(o, refresh, after1, after2)
}

/// VA 00630900: 再採番し、0062fc40 と 0062d140 を呼ぶ。
pub fn renumber_0900<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut RenOwner<T>, refresh: &mut dyn FnMut(&mut T), after1: &mut A1, after2: &mut A2,
) {
    renumber_a(o, refresh, after1, after2)
}

/// VA 00630980: 再採番し、0062fd60 と 0062d290 を呼ぶ。
pub fn renumber_0980<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut RenOwner<T>, refresh: &mut dyn FnMut(&mut T), after1: &mut A1, after2: &mut A2,
) {
    renumber_a(o, refresh, after1, after2)
}

/// VA 0063df40: 再採番し、0063dce0 と 0063d4a0 を呼ぶ。
pub fn renumber_df40<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut RenOwner<T>, refresh: &mut dyn FnMut(&mut T), after1: &mut A1, after2: &mut A2,
) {
    renumber_a(o, refresh, after1, after2)
}

/// 再採番 B 系の項目: flag と値タイルを持つ。
pub struct FlagItem<T: TileProps> {
    pub flag: bool,
    pub value: T,
}

/// 再採番 B 系の所有者状態。nodes[0] が番兵ノード。
pub struct FlagOwner<T: TileProps> {
    pub unk20: f32,
    pub count: i32,
    pub nodes: Vec<Option<FlagItem<T>>>,
}

/// 再採番 B 系の共通本体。番兵から辿り、item が無いノードで break する。
fn renumber_b<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut FlagOwner<T>,
    refresh: &mut dyn FnMut(&mut T),
    after1: &mut A1,
    after2: &mut A2,
) {
    for i in 0..o.nodes.len() {
        let item = match &mut o.nodes[i] {
            Some(it) => it,
            None => break,
        };
        if !item.flag {
            let c = o.count;
            o.count += 1;
            item.value.set_f32(0xfac, c as f32, true);
            refresh(&mut item.value);
        }
    }
    after1();
    after2();
}

/// VA 00630880: unk20 と count を初期化してから再採番し、0062fb20 と 0062cff0 を呼ぶ。
pub fn renumber_0880<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut FlagOwner<T>, refresh: &mut dyn FnMut(&mut T), after1: &mut A1, after2: &mut A2,
) {
    o.unk20 = 0.0;
    o.count = 0;
    renumber_b(o, refresh, after1, after2)
}

/// VA 00630a00: 先頭 float を 0 にし count を初期化してから再採番し、0062fe80 と 0062d3e0 を呼ぶ。
pub fn renumber_0a00<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut FlagOwner<T>, refresh: &mut dyn FnMut(&mut T), after1: &mut A1, after2: &mut A2,
) {
    o.unk20 = 0.0;
    o.count = 0;
    renumber_b(o, refresh, after1, after2)
}

/// VA 00637d80: count と unk20 を初期化してから再採番し、006375d0 と 00636d70 を呼ぶ。
pub fn renumber_7d80<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut FlagOwner<T>, refresh: &mut dyn FnMut(&mut T), after1: &mut A1, after2: &mut A2,
) {
    o.count = 0;
    o.unk20 = 0.0;
    renumber_b(o, refresh, after1, after2)
}

/// 再採番 C 系（00630a80）: 番兵から辿り item が無いノードで停止、hidden で判定する。
pub struct HiddenFlagOwner<T: TileProps> {
    pub scroll: f32,
    pub count: i32,
    pub nodes: Vec<Option<RenItem<T>>>,
}

/// VA 00630a80: scroll と count を初期化してから再採番し、0062ffa0 と 0062d530 を呼ぶ。
pub fn renumber_0a80<T: TileProps, A1: FnMut(), A2: FnMut()>(
    o: &mut HiddenFlagOwner<T>, refresh: &mut dyn FnMut(&mut T), after1: &mut A1, after2: &mut A2,
) {
    o.scroll = 0.0;
    o.count = 0;
    for i in 0..o.nodes.len() {
        let item = match &mut o.nodes[i] {
            Some(it) => it,
            None => break,
        };
        if !item.hidden {
            let index = o.count;
            o.count += 1;
            item.tile.set_f32(0xfac, index as f32, true);
            refresh(&mut item.tile);
        }
    }
    after1();
    after2();
}

/// VA 00630e70 (WRAP-2CALL): リストへ挿入し、00630880 を呼ぶ。
pub fn wrap_insert_renumber<I: FnMut(usize), R: FnMut()>(item: usize, insert: &mut I, renumber: &mut R) {
    insert(item);
    renumber();
}

/// VA 00630f10 (WRAP-2CALL): メンバへ挿入し、00630900 を呼ぶ。
pub fn wrap_insert_renumber_f10<I: FnMut(usize), R: FnMut()>(value: usize, insert: &mut I, renumber: &mut R) {
    insert(value);
    renumber();
}

/// VA 00630fb0 (WRAP-2CALL): リストへ挿入し、00630980 を呼ぶ。
pub fn wrap_insert_renumber_fb0<I: FnMut(usize), R: FnMut()>(item: usize, insert: &mut I, renumber: &mut R) {
    insert(item);
    renumber();
}

/// VA 00631050 (WRAP-2CALL): リストへ挿入し、00630a00 を呼ぶ。
pub fn wrap_insert_renumber_050<I: FnMut(i32), R: FnMut()>(a: i32, insert: &mut I, renumber: &mut R) {
    insert(a);
    renumber();
}

/// VA 006310f0 (WRAP-2CALL): メンバへ挿入し、00630a80 を呼ぶ。
pub fn wrap_insert_renumber_0f0<I: FnMut(i32), R: FnMut()>(value: i32, insert: &mut I, renumber: &mut R) {
    insert(value);
    renumber();
}

/// VA 00633d30 (WRAP-2CALL): エントリへ挿入し、0062a0e0 を呼ぶ。
pub fn wrap_insert_renumber_d30<I: FnMut(i32), R: FnMut()>(value: i32, insert: &mut I, renumber: &mut R) {
    insert(value);
    renumber();
}

/// VA 006382c0 (WRAP-2CALL): リストへ挿入し、00637d80 を呼ぶ。
pub fn wrap_insert_renumber_2c0<I: FnMut(usize), R: FnMut()>(value: usize, insert: &mut I, renumber: &mut R) {
    insert(value);
    renumber();
}

/// VA 0063e210 (WRAP-2CALL): メンバへ挿入し、0063df40 を呼ぶ。
pub fn wrap_insert_renumber_210<I: FnMut(i32), R: FnMut()>(arg: i32, insert: &mut I, renumber: &mut R) {
    insert(arg);
    renumber();
}

/// VA 00625620: 2 つのメンバリストへ同じ項目を順に挿入する（各 (item, 0)）。
pub fn insert_into_two<I1: FnMut(usize, i32), I2: FnMut(usize, i32)>(
    item: usize, first: &mut I1, second: &mut I2,
) {
    first(item, 0);
    second(item, 0);
}

/// VA 00631f50: second, first の順に特性 0xfa3 へ 0.0 を書く。
pub fn zero_two_tiles<T: TileProps>(first: &mut T, second: &mut T) {
    second.set_f32(0xfa3, 0.0, true);
    first.set_f32(0xfa3, 0.0, true);
}

/// VA 006398e0: 3 つのメンバタイルへ順に特性 0xfa3 へ 0.0 を書く。
pub fn zero_three_tiles<T: TileProps>(t5c: &mut T, t58: &mut T, t4c: &mut T) {
    t5c.set_f32(0xfa3, 0.0, true);
    t58.set_f32(0xfa3, 0.0, true);
    t4c.set_f32(0xfa3, 0.0, true);
}
