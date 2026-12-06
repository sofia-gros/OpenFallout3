//! B101 前半: スイープ&プルーン、キー構築、単純アクセサ群 (台帳 G031、VA 00a45xxx 帯)。
//! 未モデル化 callee は名前つきシーム (クロージャ引数) として分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_model::{str_eq, HkArr, V4};

/// スイープ境界 (minX でソート済みリストの要素)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SweepBounds {
    pub min_x: f32,
    pub key: i32,
}

/// スイープ結果ペア。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SweepPair {
    pub a: i32,
    pub b: i32,
}

/// VA 00a450c0: 2 本のソート済み境界リストをマージ走査し、重なりペアを書き出す。
/// 片側 1 要素分の衝突処理はシーム collide_one に委ねる
/// (シームは書き込み位置を進めた新しい位置を返す)。戻り値は書けたペア数。
#[allow(clippy::too_many_arguments)]
pub fn sweep_prune(
    mut a: &[SweepBounds],
    mut b: &[SweepBounds],
    pairs: &mut [SweepPair],
    capacity: i32,
    skipped: &mut i32,
    collide_one: &mut dyn FnMut(bool, &[SweepBounds], &[SweepBounds], &mut [SweepPair], usize, &mut i32) -> usize,
) -> i32 {
    let end = capacity.max(0) as usize;
    let mut out = 0usize;
    loop {
        if a[0].min_x > b[0].min_x {
            out = collide_one(true, b, a, pairs, out, skipped);
            b = &b[1..];
            if b.is_empty() {
                break;
            }
        } else {
            out = collide_one(false, a, b, pairs, out, skipped);
            a = &a[1..];
            if a.is_empty() {
                break;
            }
        }
        let _ = end;
    }
    out as i32
}

/// VA 00a45470: 所有オブジェクトのコンストラクタ呼び出しのみ (本体はシーム)。
pub fn call_ctor(seam_ctor: &mut dyn FnMut()) {
    seam_ctor();
}

/// VA 00a45930: Vec4 を 4 フィールドへ順にコピーする。
pub fn copy_vec4(dst: &mut V4, v: &V4) {
    dst.x = v.x;
    dst.y = v.y;
    dst.z = v.z;
    dst.w = v.w;
}

/// キー構築用要素 (開始位置と個数)。
#[derive(Clone, Copy, Debug, Default)]
pub struct KeyElem {
    pub start: i32,
    pub count: i32,
}

/// VA 00a45950 の所有者モデル。
#[derive(Default)]
pub struct KeyBuilder {
    pub elems: Vec<KeyElem>,
    pub shift: i32,
    pub keys: HkArr<i32>,
    pub built: bool,
    pub mode: i8,
}

/// VA 00a45950: 開始位置を累積し、(j << (32-shift)) | m のキーを生成して格納する。
/// キー変換はシーム (同じ引数で 2 回呼ばれる原典トレースをそのまま保つ)。
pub fn build_keys(
    o: &mut KeyBuilder,
    a1: i32,
    a2: i32,
    make_key: &mut dyn FnMut(i32, i32, bool) -> i32,
) {
    let mut total = 0i32;
    for i in 0..o.elems.len() {
        o.elems[i].start = total;
        total += o.elems[i].count;
    }
    o.keys.grow_for(total);
    let mut k = 0i32;
    for j in 0..o.elems.len() {
        for m in 0..o.elems[j].count {
            let key = (j as i32) << (32 - o.shift) | m;
            let _ = make_key(key, a1, a2 != 5);
            let v = make_key(key, a1, a2 != 5);
            if (k as usize) < o.keys.data.len() {
                o.keys.data[k as usize] = v;
            } else {
                o.keys.data.push(v);
            }
            k += 1;
        }
    }
    o.built = true;
    o.mode = a2 as i8;
}

/// 要素モデル (56 バイト要素の下書き表現)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Elem56 {
    pub unk20: i32,
    pub unk28: i32,
    pub unk30: i32,
}

/// VA 00a45c30: 配列へ要素を memcpy 追加し、unk20==0 なら定数ポインタ相当値を補う。
/// 定数ポインタ (ゼロベクトル静的値) はシーム値 zero_ptr で受ける。
pub fn push_element(arr: &mut HkArr<Elem56>, source: &Elem56, zero_ptr: i32) {
    if arr.size() == arr.capacity() {
        arr.grow_for(arr.size() + 1);
    }
    arr.data.push(*source);
    let dest = arr.data.last_mut().unwrap();
    if dest.unk20 == 0 {
        dest.unk30 = 1;
        dest.unk28 = zero_ptr;
        dest.unk20 = zero_ptr;
    }
}

/// アクション (VA 00a45d00 のコンストラクタ結果)。
#[derive(Clone, Debug)]
pub struct Action {
    pub scale: V4,
    pub entity: i32,
    pub kind: i32,
    pub strength: f32,
}

/// VA 00a45d00: scale=(1,1,1,1)、kind=6 で初期化する。
pub fn action_new(s: f32, e: i32) -> Action {
    Action { scale: V4::new(1.0, 1.0, 1.0, 1.0), entity: e, kind: 6, strength: s }
}

/// 部品モデル (materialType を持つ)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Part {
    pub material_type: i32,
}

/// VA 00a45d60: finishing 時、各部品の materialType==0 を 1 に直し、type=0x16。
pub fn collection_finish(parts: &mut [Part], finishing: bool) -> i32 {
    if finishing {
        for p in parts.iter_mut() {
            if p.material_type == 0 {
                p.material_type = 1;
            }
        }
    }
    0x16
}

/// セクションヘッダ (VA 00a45e90)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SectionHeader {
    pub end_offset: i32,
    pub imports_offset: i32,
    pub exports_offset: i32,
}

/// VA 00a45e90: 各セクションで endOffset=importsOffset、exportsOffset=endOffset。
pub fn fix_section_offsets(sections: &mut [SectionHeader]) {
    for s in sections.iter_mut() {
        s.end_offset = s.imports_offset;
        s.exports_offset = s.end_offset;
    }
}

/// VA 00a45ec0 (HELD→下書き: 純算術で自明なため): a==0 なら 0。
/// idx=a/4 から idx% b を引いた位置から、負でない要素まで b ずつ戻り、idx+b を返す。
pub fn table_probe(a: i32, b: i32, table: &[i32]) -> i32 {
    if a == 0 {
        return a;
    }
    let mut idx = a / 4;
    idx -= idx % b;
    while table[idx as usize] < 0 {
        idx -= b;
    }
    idx + b
}

/// パックファイルヘッダ (VA 00a45ef0 用)。
#[derive(Clone, Debug, Default)]
pub struct PackfileHeader {
    pub contents_version: String,
    pub file_version: i32,
}

/// VA 00a45ef0: contentsVersion の先頭バイトが 0xff でなければそれを返す。
/// fileVersion==1/2 の場合の静的文字列はシーム値で受ける。該当なしは None。
pub fn contents_version<'a>(
    header: &'a PackfileHeader,
    ver1: &'a str,
    ver2: &'a str,
) -> Option<&'a str> {
    let version = header.contents_version.as_str();
    if version.as_bytes().first().copied() != Some(0xff) {
        return Some(version);
    }
    if header.file_version == 1 {
        return Some(ver1);
    }
    if header.file_version == 2 {
        Some(ver2)
    } else {
        None
    }
}

/// VA 00a45f20: 終端 0 の名前表を走査し、context と長さ一致で一致すれば true。
pub fn name_in_table(table: &[&str], context: &str) -> bool {
    let mut index = 0usize;
    if !table.is_empty() && !table[0].is_empty() {
        loop {
            let value = table[index];
            let length = value.len();
            if context.len() >= length && &context[..length] == value {
                return true;
            }
            index += 1;
            if index >= table.len() || table[index].is_empty() {
                break;
            }
        }
    }
    false
}

/// VA 00a45f70: 名前が hkClass / hkClassMember / hkClassEnum / hkClassEnumItem の
/// いずれとも異なれば 1、どれかと一致すれば 0。
pub fn class_name_is_custom(name: &str) -> i32 {
    if !str_eq(name, "hkClass")
        && !str_eq(name, "hkClassMember")
        && !str_eq(name, "hkClassEnum")
        && !str_eq(name, "hkClassEnumItem")
    {
        return 1;
    }
    0
}

/// VA 00a45ff0 (HELD→下書き: 単純 getter のため): 内側オブジェクトの unk14 を返す。
pub fn outer_get_inner14(inner14: i32) -> i32 {
    inner14
}
