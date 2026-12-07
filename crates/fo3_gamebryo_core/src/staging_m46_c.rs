//! その他の小物レコード・委譲系の下書き群。

/// 4 成分ベクトルをスカラー倍した新しいベクトルを返す。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ProductVector {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

pub fn scale_product_vector(factor: f32, input: &ProductVector) -> ProductVector {
    ProductVector {
        x: input.x * factor,
        y: input.y * factor,
        z: input.z * factor,
        w: input.w * factor,
    }
}

/// レコードの初期化: 浮動小数 3 件と符号なしバイト 1 件を零へ、整数 1 件へ引数を入れる。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ResettableMotion {
    pub flag: u8,
    pub f4: f32,
    pub f8: f32,
    pub fc: f32,
    pub i10: i32,
    pub i14: i32,
    pub b18: u8,
    pub b19: u8,
}

pub fn reset_motion(record: &mut ResettableMotion, value: i32) {
    record.f4 = 0.0;
    record.f8 = 0.0;
    record.flag = 0;
    record.fc = 0.0;
    record.i10 = 0;
    record.i14 = value;
    record.b19 = 0;
    record.b18 = 0;
}

/// 値フィールドに 8 を持つレコードを構築する（基底構築の後の代入）。
pub fn new_value_eight_record() -> u16 {
    8
}

/// 値フィールドに 0 を持つレコードを構築する（基底構築の後の代入）。
pub fn new_value_zero_record() -> u16 {
    0
}

/// 基底フィールド群（4/8 は 1、それ以外は 0）を既定構築し、派生側では何も追加しない。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct FlagBaseRecord {
    pub a4: i32,
    pub a8: i32,
    pub ac: i32,
    pub a10: i32,
}

pub fn new_flag_base_record() -> FlagBaseRecord {
    FlagBaseRecord { a4: 0, a8: 1, ac: 0, a10: 0 }
}

/// 基底で 1 になる短整数フィールドを持つレコード（引数は使わない）。
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct WordFlagRecord {
    pub w4: u16,
    pub w6: u16,
}

pub fn new_word_flag_record(_arg: i32) -> WordFlagRecord {
    // 正典では w4 は未初期化のまま。ここでは 0 でデータモデル化する（検証段階で要確認）。
    WordFlagRecord { w4: 0, w6: 1 }
}

/// 子オブジェクトがあればその仮想呼び出し結果を、無ければ 0 を返す。
pub fn child_value_or_zero<T, F: FnOnce(&T) -> i32>(child: Option<&T>, call: F) -> i32 {
    if let Some(c) = child {
        return call(c);
    }
    0
}

/// 子オブジェクトがあれば引数付きで委譲する。
pub fn delegate_to_child<T, F: FnOnce(&mut T, i32)>(child: Option<&mut T>, arg: i32, call: F) {
    if let Some(c) = child {
        call(c, arg);
    }
}

/// 対象へ 2 値（第 2 値は -1 して）渡し、自分自身を返すための委譲。
pub fn forward_pair_minus_one<F: FnMut(i32, i32)>(a: i32, b: i32, mut call: F) {
    call(a, b - 1);
}

/// ペア値の所有者コピー: 相手がいれば子同士の委譲を行い、ペアを順序どおりコピーする。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct PairOwner {
    pub first: u32,
    pub second: u32,
}

pub fn copy_pair_owner<F: FnMut()>(dest: &mut PairOwner, other: Option<&PairOwner>, has_child: bool, mut delegate_child: F) {
    if let Some(o) = other {
        if has_child {
            delegate_child();
        }
        let high = o.second;
        dest.first = o.first;
        dest.second = high;
    }
}

/// 短整数 4 件と 4 成分ベクトル 6 件のコピー代入（パディングは写さない）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct SkinWeightsRecord {
    pub s0: u16,
    pub s1: u16,
    pub s2: u16,
    pub s3: u16,
    pub vectors: [[f32; 4]; 6],
}

pub fn assign_skin_weights(dest: &mut SkinWeightsRecord, other: &SkinWeightsRecord) {
    dest.s0 = other.s0;
    dest.s1 = other.s1;
    dest.s2 = other.s2;
    dest.s3 = other.s3;
    for i in 0..6 {
        dest.vectors[i] = other.vectors[i];
    }
}

/// 8 成分値をメンバーへ成分順にコピーしてから後処理コールバックを呼ぶ。
pub fn copy_eight_and_notify<F: FnMut(&[f32; 8])>(dest: &mut [f32; 8], src: &[f32; 8], mut notify: F) {
    for i in 0..8 {
        dest[i] = src[i];
    }
    notify(dest);
}

/// ベクトルをコピーし、w 成分だけ引数で置き換える。
pub fn copy_vector_with_w(dest: &mut [f32; 4], src: &[f32; 4], w: f32) {
    *dest = *src;
    dest[3] = w;
}

/// 2 次元配列データへの添字アクセス（stride * y + x）。
pub fn grid_value(data: &[f32], stride: i32, x: i32, y: i32) -> f32 {
    data[(stride * y + x) as usize]
}

/// 定数でレコードを初期化する（フラグ 1、識別値、サイズ値）。
#[derive(Clone, Copy, Default, PartialEq, Eq, Debug)]
pub struct ConstantInitRecord {
    pub value0: u32,
    pub flag: u16,
    pub value8: u32,
}

pub fn init_constant_record(record: &mut ConstantInitRecord) {
    record.flag = 1;
    record.value0 = 0xe85764;
    record.value8 = 0x20000;
}

/// フィールドを退避して 0 にし、コールバック後に復元する。
pub fn with_field_cleared<F: FnMut(i32)>(field: &mut i32, arg: i32, mut call: F) {
    let saved = *field;
    *field = 0;
    call(arg);
    *field = saved;
}

/// 子へ同じ値を 2 回渡す委譲。
pub fn forward_value_twice<F: FnMut(i32, i32)>(value: i32, mut call: F) {
    call(value, value);
}

/// フラグで 2 つ／1 つのコールバックを選ぶ。
pub fn dispatch_by_flag<F2: FnMut(u32, u32), F1: FnMut(u32)>(a: u32, b: u32, flag: u8, mut two: F2, mut one: F1) {
    if flag != 0 {
        two(a, b);
    } else {
        one(a);
    }
}

/// 原子があれば、その保持値をそのままセッタへ渡す。
pub fn reapply_constraint<T: Copy, F: FnMut(T)>(constraint: Option<T>, mut apply: F) {
    if let Some(c) = constraint {
        apply(c);
    }
}

/// パーツのフィールド値を読み、2 つの委譲を順に行う。
/// 第 1 委譲へはフィールド値、第 2 委譲へはパーツ自身を渡す。
pub fn forward_part_field<F1: FnMut(i32), F2: FnMut(i32)>(
    part: i32,
    field_value: i32,
    mut first: F1,
    mut second: F2,
) {
    first(field_value);
    second(part);
}

/// 前処理コールバックの後に引数付きコールバックを行う（2 種）。
pub fn run_then_forward<FP: FnMut(), FF: FnMut(i32)>(arg: i32, mut pre: FP, mut forward: FF) {
    pre();
    forward(arg);
}

/// 子の計算結果を 0 引数で返す委譲。
pub fn call_child_with_zero<F: FnOnce(i32) -> i32>(call: F) -> i32 {
    call(0)
}

/// 3 つの取得結果を読み取り、集約コールバックへ順に渡す。
pub fn gather_three_and_forward<FA: FnOnce() -> i32, FB: FnOnce() -> i32, FC: FnOnce() -> i32, FF: FnMut(i32, i32, i32)>(
    get_a: FA,
    get_b: FB,
    get_c: FC,
    mut forward: FF,
) {
    let a = get_a();
    let b = get_b();
    let c = get_c();
    forward(a, b, c);
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn basics() {
        let v = ProductVector { x: 1.0, y: -2.0, z: 3.0, w: 4.0 };
        assert_eq!(scale_product_vector(2.0, &v).y, -4.0);
        let mut m = ResettableMotion::default();
        m.i14 = 99;
        reset_motion(&mut m, 7);
        assert_eq!(m.i14, 7);
        assert_eq!(new_value_eight_record(), 8);
        assert_eq!(new_flag_base_record().a8, 1);
        assert_eq!(new_word_flag_record(3).w6, 1);
        assert_eq!(grid_value(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0], 3, 1, 1), 4.0);
        let mut r = ConstantInitRecord::default();
        init_constant_record(&mut r);
        assert_eq!(r.value0, 0xe85764);
        let mut f = 42;
        let mut seen = -1;
        with_field_cleared(&mut f, 5, |a| seen = a);
        assert_eq!(seen, 5);
        assert_eq!(f, 42);
        let mut dest = PairOwner::default();
        let other = PairOwner { first: 3, second: 4 };
        let mut delegated = false;
        copy_pair_owner(&mut dest, Some(&other), true, || delegated = true);
        assert!(delegated);
        assert_eq!(dest, other);
    }
}
