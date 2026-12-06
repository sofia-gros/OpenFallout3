//! 複製・境界体積・デコード・レイキャストの下書き群 (台帳 G025 行
//! 241〜264)。根拠は各行のトレースと正典本体。表データはシーム値、
//! 算術と走査順序はトレースどおりに写す。

use crate::hk_lazy_create::mul4;

/// addReference 要素 (VA 00915f80 のインライン):
/// memorySizeAndFlags が非 0 のときだけ referenceCount を増やす。
pub fn add_reference(mem_size_and_flags: u16, reference_count: &mut i16) {
    if mem_size_and_flags != 0 {
        *reference_count += 1;
    }
}

/// VA 00915f80: コンストラクタ。boundingVolume の addReference を
/// 呼ぶ (bound / shape の保持自体はモデル外)。
pub fn va_00915f80_ctor(mem_size_and_flags: u16, reference_count: &mut i16) {
    add_reference(mem_size_and_flags, reference_count);
}

/// VA 00915b70: 複製。前処理シーム (dest, map) → dest->marker =
/// 自分の marker → dest 配列の容量確保シーム (自分の entries.size)
/// → 各エントリを順に Append し、反復ごとに dest->marker = 0 と
/// dest の後処理シームを呼ぶ (後二者は正典本体でループ内にある
/// ことを確認した)。
pub fn va_00915b70_clone(
    own_marker: u32,
    own_entries: &[u64],
    pre: impl Fn(),
    set_dest_marker: impl Fn(u32),
    reserve: impl Fn(usize),
    append: impl Fn(u64),
    dest_after: impl Fn(),
) {
    pre();
    set_dest_marker(own_marker);
    reserve(own_entries.len());
    for &e in own_entries.iter() {
        append(e);
        set_dest_marker(0);
        dest_after();
    }
}

/// VA 00915e30: 新しいコントローラを生成シームで作り、
/// 00915b70 (clone, &process) を呼んで返す。
pub fn va_00915e30_clone<T>(create: impl Fn() -> T, clone_into: impl Fn(&mut T)) -> T {
    let mut clone = create();
    clone_into(&mut clone);
    clone
}

/// VA 00916290: extent の各成分の符号ビットを p の符号ビットで
/// xor し、w 成分を「符号マスク & 0xe | 0x3f000000」へ書き換えて
/// out へ 4 成分コピーし、out を返す。
/// 符号マスクは (f0<0 ? 8:0)|(f1<0 ? 4:0)|(f2<0 ? 2:0)|(f3<0 ? 1:0)。
/// 書き換えは xor 後の f0..f2 と、xor 前の w の符号ではなく
/// xor 後の s.f[3] の符号で判定する (トレースの順序どおり:
/// u[3] の xor が先、次に s.f[3] の符号を読む)。
pub fn va_00916290_corner(extent: [f32; 4], p: [f32; 4], out: &mut [f32; 4]) {
    let mut s = extent;
    for i in 0..4 {
        s[i] = f32::from_bits(s[i].to_bits() ^ (p[i].to_bits() & 0x8000_0000));
    }
    let mask: u32 = (((if s[0] < 0.0 { 8 } else { 0 })
        | (if s[1] < 0.0 { 4 } else { 0 })
        | (if s[2] < 0.0 { 2 } else { 0 })
        | (if s[3] < 0.0 { 1 } else { 0 }))
        & 0xe)
        | 0x3f00_0000;
    s[3] = f32::from_bits(mask);
    *out = s;
}

/// VA 00916390: 量子化コードのデコード。left = count - 1 から
/// 0 まで逆向きに数え、各反復で code = *codes++ (前方読み)、
/// entry = table[code * 2 .. code * 2 + 4] とし、
/// out.x = scale.x * entry[0]、out.y = entry[1] * scale.y、
/// out.z = entry[2] * scale.z、out.w = entry[3] * scale.w、
/// out の 4 番目のビット列 = code | 0x3f000000 とし、out を進める。
/// table はデータ側シーム (2 次元表を 1 次元で表す)。
/// 乗算の被演算子順序 (x は scale が先、他は entry が先) も写す。
pub fn va_00916390_decode(
    codes: &[u16],
    count: i32,
    table: &[f32],
    scale: [f32; 4],
    output: &mut [[f32; 4]],
) {
    let mut src = 0usize;
    let mut dst = 0usize;
    let mut left = count - 1;
    while left >= 0 {
        let first_scale = scale[0];
        let code = codes[src];
        src += 1;
        let base = code as usize * 2;
        let entry = [table[base], table[base + 1], table[base + 2], table[base + 3]];
        output[dst][0] = first_scale * entry[0];
        output[dst][1] = entry[1] * scale[1];
        output[dst][2] = entry[2] * scale[2];
        output[dst][3] = entry[3] * scale[3];
        output[dst][3] = f32::from_bits(code as u32 | 0x3f00_0000);
        dst += 1;
        left -= 1;
    }
}

/// VA 009167d0 のマスク要素: 点が maxExt 以上 (hi) / minExt 以下
/// (lo) の成分ビット (8, 4, 2, 1) を作り & 0xe する。
pub fn va_009167d0_masks(p: [f32; 4], min_ext: [f32; 4], max_ext: [f32; 4]) -> (u32, u32) {
    let hi = ((if p[0] >= max_ext[0] { 8 } else { 0 })
        | (if p[1] >= max_ext[1] { 4 } else { 0 })
        | (if p[2] >= max_ext[2] { 2 } else { 0 })
        | (if p[3] >= max_ext[3] { 1 } else { 0 }))
        & 0xe;
    let lo = ((if p[0] <= min_ext[0] { 8 } else { 0 })
        | (if p[1] <= min_ext[1] { 4 } else { 0 })
        | (if p[2] <= min_ext[2] { 2 } else { 0 })
        | (if p[3] <= min_ext[3] { 1 } else { 0 }))
        & 0xe;
    (hi, lo)
}

/// VA 009167d0: 箱形状へのレイキャスト (スラブ法)。
/// maxExt = 全成分 radius + halfExtents、minExt = その否定。
/// 早期棄却: (hiA & hiB) || (loA & loB) || !(loA | hiA) なら false。
/// 2 パス (pass 1: hi 側で sign = +1 相当、pass 0: lo 側で
/// sign = -1 相当) で i = 2, 1, 0 の順に面を調べ、
/// t = distA / (distA - distB) を計算する。outside の面では
/// t >= tEnter なら tEnter と法線を更新し、内側の面では
/// !(t > tExit) なら tExit を更新し tExit < tEnter なら false。
/// sign の値は表シーム (パスごとに +側 / -側の符号列) として受ける。
/// 戻り値は (当たったか, tEnter, 法線)。
pub fn va_009167d0_raycast(
    from: [f32; 4],
    to: [f32; 4],
    half_extents: [f32; 4],
    radius: f32,
    hit_fraction: f32,
    sign_hi: [f32; 3],
    sign_lo: [f32; 3],
) -> (bool, f32, [f32; 4]) {
    let max_ext = [
        radius + half_extents[0],
        radius + half_extents[1],
        radius + half_extents[2],
        radius + half_extents[3],
    ];
    let min_ext = [-max_ext[0], -max_ext[1], -max_ext[2], -max_ext[3]];
    let (hi_a, lo_a) = va_009167d0_masks(from, min_ext, max_ext);
    let (hi_b, lo_b) = va_009167d0_masks(to, min_ext, max_ext);
    if (hi_a & hi_b) != 0 || (lo_a & lo_b) != 0 || (lo_a | hi_a) == 0 {
        return (false, 0.0, [0.0; 4]);
    }
    let mut t_enter = 0.0f32;
    let mut t_exit = hit_fraction;
    let masks: [u32; 3] = [8, 4, 2];
    let mut normal = [0.0f32; 4];
    let mut both = hi_a | hi_b;
    let mut outside = hi_a;
    let mut signs = sign_hi;
    for pass in (0..=1).rev() {
        let _ = pass;
        for i in (0..=2usize).rev() {
            let m = masks[i];
            if both & m != 0 {
                let d = min_ext[i];
                let sign = signs[i];
                let dist_a = sign * from[i] + d;
                let dist_b = d + sign * to[i];
                let t = dist_a / (dist_a - dist_b);
                if outside & m != 0 {
                    if t >= t_enter {
                        t_enter = t;
                        normal = [0.0; 4];
                        normal[i] = sign;
                    }
                } else if !(t > t_exit) {
                    t_exit = t;
                    if t_exit < t_enter {
                        return (false, t_enter, normal);
                    }
                }
            }
        }
        both = lo_a | lo_b;
        outside = lo_a;
        signs = sign_lo;
    }
    (true, t_enter, normal)
}

/// VA 00916c50: 変換済み箱の AABB。he_i は halfExtents の成分 i を
/// 全成分へブロードキャストしたもの (w は潰れる)。回転列との
/// 成分乗算 → 絶対値 → 合計し、extraRadius を z 分へ加え、
/// max = tx + ty + tz'、min = -max とし、両方へ平行移動を加える。
/// 回転列と平行移動は変換シーム値として受ける。
pub fn va_00916c50_aabb(
    rotation_cols: [[f32; 4]; 3],
    translation: [f32; 4],
    half_extents: [f32; 4],
    extra_radius: f32,
) -> ([f32; 4], [f32; 4]) {
    let broadcast = |i: usize| -> [f32; 4] { [half_extents[i]; 4] };
    let mut tx = mul4(broadcast(0), rotation_cols[0]);
    let mut ty = mul4(broadcast(1), rotation_cols[1]);
    let mut tz = mul4(broadcast(2), rotation_cols[2]);
    for v in [&mut tx, &mut ty, &mut tz] {
        for i in 0..4 {
            v[i] = v[i].abs();
        }
    }
    // このアドレスの setAll3 は w 成分へも a を入れる
    // (0090f290 の setAll3 は w = 0 であり、別物)。
    let extra = [extra_radius; 4];
    for i in 0..4 {
        tz[i] += extra[i];
    }
    let mut max = [tx[0] + ty[0], tx[1] + ty[1], tx[2] + ty[2], tx[3] + ty[3]];
    for i in 0..4 {
        max[i] += tz[i];
    }
    let mut min = [-max[0], -max[1], -max[2], -max[3]];
    for i in 0..4 {
        max[i] += translation[i];
        min[i] += translation[i];
    }
    (min, max)
}

/// VA 00916fc0: AABB (シーム) から中心を計算する。
/// x は (max + min) * 0.5、y は (min + max) * 0.5 (加算順序は
/// 正典の成分ごとの表記どおりだが値は同じ)、z, w も同様。
pub fn va_00916fc0_center(aabb_min: [f32; 4], aabb_max: [f32; 4]) -> [f32; 4] {
    [
        (aabb_max[0] + aabb_min[0]) * 0.5,
        (aabb_min[1] + aabb_max[1]) * 0.5,
        (aabb_max[2] + aabb_min[2]) * 0.5,
        (aabb_max[3] + aabb_min[3]) * 0.5,
    ]
}

/// 外積要素 (VA 00917120 のインライン): w = 0。
pub fn cross4(a: [f32; 4], b: [f32; 4]) -> [f32; 4] {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
        0.0,
    ]
}

/// VA 00917120: d = in - pos (xyz) とし、out = cross(axis, d) +
/// offset (成分加算) を書き出す。
pub fn va_00917120_point(
    pos: [f32; 4],
    axis: [f32; 4],
    offset: [f32; 4],
    input: [f32; 4],
) -> [f32; 4] {
    let d = [input[0] - pos[0], input[1] - pos[1], input[2] - pos[2], 0.0];
    let mut out = cross4(axis, d);
    for i in 0..4 {
        out[i] += offset[i];
    }
    out
}

/// VA 00917050: out の初期化 (t = コールバックの f、flags = -1、
/// b = -1、c = 0) → 仮想シームで ok と out.v を得て、ok なら
/// p2 の行列で v を変換し (各成分は c1*y + c0*x + c2*z の順)、
/// w = 0 とし、コールバックシーム (apCb, p2, out) を呼ぶ。
/// 行列は列 c0, c1, c2 で受ける。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Out17050 {
    pub t: f32,
    pub flags: i32,
    pub b: i32,
    pub c: i32,
    pub v: [f32; 4],
}

/// VA 00917050 本体。
pub fn va_00917050_transform(
    t_value: f32,
    cols: [[f32; 4]; 3],
    query: impl Fn(&mut Out17050) -> bool,
    callback: impl Fn(&Out17050),
) {
    let mut out = Out17050 { t: t_value, flags: -1, b: -1, c: 0, v: [0.0; 4] };
    let ok = query(&mut out);
    if ok {
        let (v0, v1, v2) = (out.v[0], out.v[1], out.v[2]);
        let (c0, c1, c2) = (cols[0], cols[1], cols[2]);
        out.v = [
            c1[0] * v1 + c0[0] * v0 + c2[0] * v2,
            c1[1] * v1 + c0[1] * v0 + c2[1] * v2,
            c1[2] * v1 + c0[2] * v0 + c2[2] * v2,
            0.0,
        ];
        callback(&out);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn add_ref() {
        let mut rc = 1i16;
        add_reference(0, &mut rc);
        assert_eq!(rc, 1);
        add_reference(8, &mut rc);
        assert_eq!(rc, 2);
    }

    #[test]
    fn clone_00915b70_loop_marks() {
        let log = RefCell::new(Vec::new());
        va_00915b70_clone(
            7,
            &[10, 20],
            || log.borrow_mut().push("pre".into()),
            |m| log.borrow_mut().push(format!("mark{}", m)),
            |n| log.borrow_mut().push(format!("res{}", n)),
            |e| log.borrow_mut().push(format!("app{}", e)),
            || log.borrow_mut().push("after".into()),
        );
        assert_eq!(
            *log.borrow(),
            vec!["pre", "mark7", "res2", "app10", "mark0", "after", "app20", "mark0", "after"]
        );
    }

    #[test]
    fn corner_00916290() {
        let mut out = [0.0; 4];
        va_00916290_corner([1.0, 2.0, 3.0, 4.0], [-1.0, 1.0, -1.0, 1.0], &mut out);
        assert_eq!(out[0], -1.0);
        assert_eq!(out[1], 2.0);
        assert_eq!(out[2], -3.0);
        // w: xor 後は 4.0 (正) → マスクは f0, f2 が負で 8|2 = 0xa、
        // & 0xe = 0xa、| 0x3f000000。
        assert_eq!(out[3], f32::from_bits(0x3f00_000a));
    }

    #[test]
    fn decode_00916390() {
        // code 1 → entry は table[2..6]。
        let table = [10.0, 11.0, 12.0, 13.0, 20.0, 21.0, 22.0, 23.0];
        let mut output = [[0.0; 4]; 2];
        va_00916390_decode(&[1, 0], 2, &table, [2.0, 3.0, 4.0, 5.0], &mut output);
        assert_eq!(output[0][0], 2.0 * 12.0);
        assert_eq!(output[0][1], 13.0 * 3.0);
        assert_eq!(output[0][2], 20.0 * 4.0);
        assert_eq!(output[0][3], f32::from_bits(1 | 0x3f00_0000));
        assert_eq!(output[1][0], 2.0 * 10.0);
        assert_eq!(output[1][3], f32::from_bits(0x3f00_0000));
    }

    #[test]
    fn raycast_009167d0() {
        // 箱 [-1,1]^3 (half=1, radius=0)、from=(2,0,0) to=(-2,0,0)。
        // hi 側パス sign=+1: d = minExt.x = -1、
        // distA = 2 + -1 = 1、distB = -1 + -2 = -3、t = 1/4 = 0.25。
        let (hit, t, n) = va_009167d0_raycast(
            [2.0, 0.0, 0.0, 0.0],
            [-2.0, 0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0, 0.0],
            0.0,
            1.0,
            [1.0, 1.0, 1.0],
            [-1.0, -1.0, -1.0],
        );
        assert!(hit);
        assert_eq!(t, 0.25);
        assert_eq!(n, [1.0, 0.0, 0.0, 0.0]);
        // 両端とも外側 (hi 同士) は早期棄却。
        let (hit2, _, _) = va_009167d0_raycast(
            [2.0, 0.0, 0.0, 0.0],
            [3.0, 0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0, 0.0],
            0.0,
            1.0,
            [1.0; 3],
            [-1.0; 3],
        );
        assert!(!hit2);
        // 内側同士は (loA|hiA) == 0 で棄却。
        let (hit3, _, _) = va_009167d0_raycast(
            [0.0; 4],
            [0.5, 0.0, 0.0, 0.0],
            [1.0, 1.0, 1.0, 0.0],
            0.0,
            1.0,
            [1.0; 3],
            [-1.0; 3],
        );
        assert!(!hit3);
    }

    #[test]
    fn aabb_00916c50() {
        // 恒等回転、half=(1,2,3)、extra=0、移動なし:
        // max = (1,2,3)、min = (-1,-2,-3)。
        let (min, max) = va_00916c50_aabb(
            [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
            [0.0; 4],
            [1.0, 2.0, 3.0, 0.0],
            0.0,
        );
        assert_eq!(max, [1.0, 2.0, 3.0, 0.0]);
        assert_eq!(min, [-1.0, -2.0, -3.0, 0.0]);
        // 平行移動 (10,0,0) と extra 0.5 (z 成分へ加わる)。
        let (min2, max2) = va_00916c50_aabb(
            [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
            [10.0, 0.0, 0.0, 0.0],
            [1.0, 2.0, 3.0, 0.0],
            0.5,
        );
        assert_eq!(max2, [11.5, 2.5, 3.5, 0.5]);
        assert_eq!(min2, [8.5, -2.5, -3.5, -0.5]);
    }

    #[test]
    fn center_and_point() {
        assert_eq!(
            va_00916fc0_center([-1.0, -2.0, -3.0, -4.0], [3.0, 4.0, 5.0, 6.0]),
            [1.0, 1.0, 1.0, 1.0]
        );
        // axis=(0,0,1), d=(1,0,0) → cross = (0*0-1*0, 1*1-0*0, 0) = (0,1,0)。
        let p = va_00917120_point([0.0; 4], [0.0, 0.0, 1.0, 0.0], [10.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0]);
        assert_eq!(p, [10.0, 1.0, 0.0, 0.0]);
    }

    #[test]
    fn transform_00917050() {
        let got = RefCell::new(Vec::new());
        va_00917050_transform(
            4.0,
            [[1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0], [0.0, 0.0, 1.0, 0.0]],
            |out| {
                assert_eq!(out.flags, -1);
                assert_eq!(out.b, -1);
                assert_eq!(out.c, 0);
                assert_eq!(out.t, 4.0);
                out.v = [1.0, 2.0, 3.0, 9.0];
                true
            },
            |out| got.borrow_mut().push(out.v),
        );
        assert_eq!(*got.borrow(), vec![[1.0, 2.0, 3.0, 0.0]]);
    }
}
