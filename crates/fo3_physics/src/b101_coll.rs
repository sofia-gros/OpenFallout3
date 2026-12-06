//! B101: 衝突検出補助群 (台帳 G031、VA 00a4d550〜00a530e0)。
//! 未モデル化 callee は名前つきシームとして分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_model::V4;

/// 衝突エントリ (VA 00a4d550)。
#[derive(Clone, Copy, Debug, Default)]
pub struct CollisionEntry {
    pub partner: i32,
    pub agent_entry: i32,
}

/// VA 00a4d550: 全エンティティの collidable を集合へ登録し、未登録パートナーの
/// エントリについて接触点生成を試み、成功したものだけを出力へ追加する。
pub fn collect_contacts(
    entities: &[Vec<CollisionEntry>],
    make_contacts: &mut dyn FnMut(i32) -> i32,
    add_out: &mut dyn FnMut(i32),
    release: &mut dyn FnMut(i32),
) {
    let mut set: Vec<i32> = Vec::new();
    for (i, entries) in entities.iter().enumerate() {
        set.push(i as i32);
        for e in entries {
            if !set.contains(&e.partner) {
                let obj = e.agent_entry;
                if make_contacts(obj) == 0 {
                    add_out(obj);
                }
                release(obj);
            }
        }
    }
}

/// VA 00a4def0: コレクションを初期化して全要素を値 1 で登録する。
pub fn build_collection(
    items: &[i32],
    init: &mut dyn FnMut(i32),
    insert: &mut dyn FnMut(i32, i32),
) -> usize {
    init(items.len() as i32);
    for it in items {
        insert(*it, 1);
    }
    items.len()
}

/// 参照エントリ (VA 00a4e1b0)。
#[derive(Clone, Copy, Debug, Default)]
pub struct RefEntry {
    pub flag: i32,
    pub count: i16,
}

/// VA 00a4e1b0: エントリの参照数を減らし 0 になれば解放シームを呼び、
/// その後末尾要素で当該スロットを置換して全体数を減らす。
pub fn remove_ref_entry(
    array: &mut Vec<RefEntry>,
    index: usize,
    release: &mut dyn FnMut(i32),
) {
    let mut entry = array[index];
    if entry.flag != 0 {
        entry.count -= 1;
        array[index] = entry;
        if entry.count == 0 {
            release(1);
        }
    }
    let last = array.len() - 1;
    let swapped = array[last];
    array[index] = swapped;
    array.truncate(last);
}

/// VA 00a4e1f0: 参照が有効なら参照数を増やしてリストへ追加する。
pub fn push_ref(list: &mut Vec<i32>, r: Option<&mut (i32, i32)>, value: i32) {
    if let Some((flags, count)) = r {
        if *flags != 0 {
            *count += 1;
        }
        list.push(value);
    }
}

/// VA 00a4e240: 参照リストの全要素へ removeReference シームを呼び、解放する。
pub fn release_all_refs(refs: &mut Vec<i32>, remove_ref: &mut dyn FnMut(i32)) {
    let n = refs.len();
    for i in 0..n {
        remove_ref(refs[i]);
    }
    refs.clear();
}

/// VA 00a4e360: 2 つの Vec4 を連続書き込みし、先頭へ型バイト 0x17 を埋め込む。
/// 加算定数はシーム値で受ける (バイナリ側 .rdata 定数)。
pub fn write_pair_record(p1: &V4, p2: &V4, buf: &mut [f32], add_const: f64) -> usize {
    buf[0] = p1.x;
    buf[1] = p1.y;
    buf[2] = p1.z;
    buf[3] = p1.w;
    buf[4] = p2.x;
    buf[5] = p2.y;
    buf[6] = p2.z;
    buf[7] = p2.w;
    buf[0] = (buf[0] as f64 + add_const) as f32;
    let bytes = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, 4) };
    bytes[0] = 0x17;
    8
}

/// VA 00a4e3c0: Vec4 と中間値を連続書き込みし、先頭へ型バイト 0x18 を埋め込む。
/// 加算定数はシーム値で受ける。書き込みは 0x20 バイト分進む。
pub fn write_single_record(src: &V4, middle: i32, buf: &mut [f32], add_const: f32) -> usize {
    buf[0] = src.x;
    buf[1] = src.y;
    buf[2] = src.z;
    buf[3] = src.w;
    buf[4] = f32::from_bits(middle as u32);
    buf[0] += add_const;
    let bytes = unsafe { std::slice::from_raw_parts_mut(buf.as_mut_ptr() as *mut u8, 4) };
    bytes[0] = 0x18;
    8
}

/// 記録レコード (VA 00a50a80)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Record {
    pub f00: f32,
    pub f30: f32,
    pub f34: f32,
    pub f38: f32,
    pub f3c: f32,
    pub f40: f32,
}

/// VA 00a50a80: スケール積を dest へ書き、レコード先頭へ型バイト 9 を埋め込んで
/// カーソルを進め、残りフィールドをスケール積と素通し値で埋める。
pub fn write_scaled_record(
    v: &[f32; 6],
    s: &[f32; 3],
    dest_f0c: &mut f32,
    records: &mut Vec<Record>,
    add_const: f64,
) {
    *dest_f0c = s[2] * v[0];
    let mut rec = Record::default();
    rec.f00 = (rec.f00 as f64 + add_const) as f32;
    let bytes = unsafe { std::slice::from_raw_parts_mut(&mut rec.f00 as *mut f32 as *mut u8, 4) };
    bytes[0] = 9;
    rec.f30 = v[2] * s[1];
    rec.f34 = v[3] * s[1];
    rec.f38 = v[1];
    rec.f3c = v[4];
    rec.f40 = v[5];
    records.push(rec);
}

/// VA 00a50bd0 (コンストラクタ骨格): 参照カウントを条件付きで増やし、
/// サブオブジェクトを確保して初期値を書く。確保はシーム。
pub fn ref_holder_new(
    cnt_flag: i32,
    cnt: &mut i16,
    alloc_sub: &mut dyn FnMut() -> [i32; 5],
) -> [i32; 5] {
    if cnt_flag != 0 {
        *cnt += 1;
    }
    let mut s = alloc_sub();
    s[0] = 0;
    s[1] = 0;
    s[2] = 0;
    s[3] = 0;
    s[4] = 0x1c;
    s
}

/// VA 00a523f0 (HELD→下書き: ポインタ加算で自明なため): オフセット 0x20 を返す。
pub fn offset_0x20() -> usize {
    0x20
}

/// 8 フィールド構造体 (VA 00a530e0 のコピーコンストラクタ)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct EightFields {
    pub first: i32,
    pub second: i32,
    pub third: i32,
    pub fourth: i32,
    pub fifth: i32,
    pub sixth: i32,
    pub seventh: i32,
    pub eighth: i32,
}

/// VA 00a530e0: 8 フィールドを順にコピーする。
pub fn copy_eight(other: &EightFields) -> EightFields {
    EightFields {
        first: other.first,
        second: other.second,
        third: other.third,
        fourth: other.fourth,
        fifth: other.fifth,
        sixth: other.sixth,
        seventh: other.seventh,
        eighth: other.eighth,
    }
}
