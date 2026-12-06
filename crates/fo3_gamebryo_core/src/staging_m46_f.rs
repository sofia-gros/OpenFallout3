//! 第 3 束: コピー・初期化・サイズ計算の下書き群。

/// コマンド追加（フラグ無し版）: 成長シーム付き追加で 0 を入れるだけ。
pub fn append_command_zero(commands: &mut Vec<i32>, capacity_flags: u32, mut grow: impl FnMut()) {
    if commands.len() as i32 == (capacity_flags & 0x3fff_ffff) as i32 {
        grow();
    }
    commands.push(0);
}

/// 行列レコードのコピー代入（浮動小数 8 件と整数 1 件）。
pub fn copy_matrix_record(dest: &mut ([f32; 8], i32), src: &([f32; 8], i32)) {
    dest.0 = src.0;
    dest.1 = src.1;
}

/// 情報レコードの入れ替えコピー: 先頭 2 件を入れ替え、浮動小数の xyz を反転し、変換を委譲する。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct SwapInfo {
    pub a: i32,
    pub b: i32,
    pub c: i32,
    pub d: i32,
    pub e: i32,
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

pub fn copy_swap_info<F: FnMut()>(out: &mut SwapInfo, input: &SwapInfo, mut apply_transform: F) {
    out.a = input.b;
    out.b = input.a;
    out.c = input.c;
    out.e = input.e;
    out.d = input.d;
    out.x = -input.x;
    out.y = -input.y;
    out.z = -input.z;
    out.w = input.w;
    apply_transform();
}

/// オブジェクト全体コピー（浮動小数 9 件・整数混在 4 件）。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ObjectCopy13 {
    pub floats_a: [f32; 9],
    pub int24: i32,
    pub float28: f32,
    pub ints: [i32; 2],
}

pub fn copy_object13(dest: &mut ObjectCopy13, src: &ObjectCopy13) {
    *dest = *src;
}

/// フィールド群のリセット: 浮動小数 4 件を 0 にし、別フィールドへグローバル値を入れる。
pub fn reset_fields_with_global(fields: &mut [f32; 4], target: &mut f32, global_value: f32) {
    fields[0] = 0.0;
    fields[1] = 0.0;
    fields[2] = 0.0;
    fields[3] = 0.0;
    *target = global_value;
}

/// 2 つのベクトルをメンバーへ成分順にコピーする。
pub fn copy_two_vectors(first_vec: &mut [f32; 4], second_vec: &mut [f32; 4], first: &[f32; 4], second: &[f32; 4]) {
    *first_vec = *first;
    *second_vec = *second;
}

/// モード設定シームを呼んでから、値とテーブルアドレス値を入れる。
pub fn init_typed_object<F: FnMut(i32)>(field08: &mut i32, field00: &mut i32, value: i32, mut set_mode: F) {
    set_mode(6);
    *field08 = value;
    *field00 = 0x00e8_6f44;
}

/// ペア配列から対象を含むペアを取り除き（詰め直し）、最後に対象へ通知する。
pub fn remove_pairs_containing(pairs: &mut Vec<(i32, i32)>, actor: i32, mut notify: impl FnMut(bool)) {
    let mut i = 0usize;
    while i < pairs.len() {
        if pairs[i].0 == actor || pairs[i].1 == actor {
            let last = pairs.pop().unwrap();
            if i < pairs.len() {
                pairs[i] = last;
            }
        } else {
            i += 1;
        }
    }
    // 正典は対象へ「リスナー自身（常に有効）」を渡して通知する。
    notify(true);
}

/// サイズ出力: 有効なら件数と件数*8、無効なら両方 0。
pub fn size_output(on: bool, count: u32, out_count: &mut u32, out_bytes: &mut u32) {
    if on {
        let n = count;
        *out_count = n;
        *out_bytes = n * 8;
    } else {
        *out_count = 0;
        *out_bytes = 0;
    }
}

/// 2 つのパートへそれぞれ引数を委譲する。
pub fn forward_to_two_parts<F1: FnMut(i32), F2: FnMut(i32)>(a: i32, b: i32, mut first: F1, mut second: F2) {
    first(a);
    second(b);
}

/// 制約データの初期化値: 参照数 1、ユーザーデータ 0、種別 4/13、軸 0・軸数 3。
pub fn rotational_constraint_defaults() -> (u16, u32, u16, u16, u8, u8) {
    (1, 0, 4, 13, 0, 3)
}

/// 形状レコードの構築: 語フィールド 3 と 0x14、ベクトル 4 件を 0、末尾を 0.0 と 1.0 にする。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ShapeRecordInit {
    pub w10: u16,
    pub w40: u16,
    pub vectors: [[f32; 4]; 4],
    pub f70: f32,
    pub f74: f32,
}

pub fn new_shape_record_init() -> ShapeRecordInit {
    ShapeRecordInit { w10: 3, w40: 0x14, vectors: [[0.0; 4]; 4], f70: 0.0, f74: 1.0 }
}

/// ノードのサイズ計算: 件数から 2 つの出力値を決める。
pub fn node_size_outputs(count: i32, out_size: &mut i32, out_u04: &mut i32) {
    let n = count;
    let a = n * 6;
    *out_u04 = a;
    *out_size = ((n + 3) & !3) + (a + n * 2) * 8;
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn bundle3_checks() {
        let mut cmds = Vec::new();
        append_command_zero(&mut cmds, 0x4000_0005, || {});
        assert_eq!(cmds, [0]);
        let mut pairs = vec![(1, 2), (3, 4), (5, 1)];
        let mut notified = 0;
        remove_pairs_containing(&mut pairs, 1, |a| notified = a as i32);
        assert_eq!(pairs, [(3, 4)]);
        assert_eq!(notified, 1);
        let (mut c, mut b) = (0u32, 0u32);
        size_output(true, 3, &mut c, &mut b);
        assert_eq!((c, b), (3, 24));
        size_output(false, 3, &mut c, &mut b);
        assert_eq!((c, b), (0, 0));
        let (mut s, mut u) = (0i32, 0i32);
        node_size_outputs(4, &mut s, &mut u);
        assert_eq!(u, 24);
        assert_eq!(s, 4 + (24 + 8) * 8);
        assert_eq!(new_shape_record_init().f74, 1.0);
    }
}
