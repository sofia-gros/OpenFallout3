//! B101: 形状・サポート関数群 (台帳 G031、VA 00a546b0〜00a58170)。
//! 未モデル化 callee は名前つきシームとして分離した。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_model::V4;

/// VA 00a546b0: ソースの 9 フィールドを順にコピーする。
pub fn copy_nine(src: &[i32; 9], dst: &mut [i32; 9]) {
    dst.copy_from_slice(src);
}

/// VA 00a558b0: 配列を解放する (vtable 差し替えはモデル外の副作用として注記のみ)。
pub fn free_array(arr: &mut Vec<i32>) {
    arr.clear();
}

/// VA 00a56770: 内部オブジェクトの仮想呼び出しシームを 1 回呼ぶ。
pub fn call_inner(call: &mut dyn FnMut()) {
    call();
}

/// VA 00a56780: シリアライザへ 2 項目を登録して確定シームを呼ぶ。
pub fn serialize_two(
    register: &mut dyn FnMut(&str, i32),
    finish: &mut dyn FnMut(),
) {
    register("CvxTranslate", 1);
    register("Child", 1);
    finish();
}

/// VA 00a567d0: サポート値に平行移動との内積を加えて返す。
pub fn support_translated(
    translation: &V4,
    direction: &V4,
    support: &mut dyn FnMut(&V4) -> f32,
) -> f32 {
    let s = support(direction);
    translation.x * direction.x + translation.y * direction.y + translation.z * direction.z + s
}

/// VA 00a568d0: サブ形状でサポート点を求め、平行移動を加える (w は不変)。
pub fn support_with_translation(sub: &mut dyn FnMut(&mut V4), translation: &V4, out: &mut V4) {
    sub(out);
    out.x += translation.x;
    out.y += translation.y;
    out.z += translation.z;
}

/// VA 00a56910: 頂点 ID 列を頂点列へ変換し、各頂点へ平行移動を加える (w は不変)。
pub fn convert_and_translate(
    convert: &mut dyn FnMut(&mut [V4]),
    translation: &V4,
    verts: &mut [V4],
) {
    convert(verts);
    for v in verts.iter_mut() {
        let mut vertex = *v;
        vertex.x += translation.x;
        vertex.y += translation.y;
        vertex.z += translation.z;
        *v = vertex;
    }
}

/// VA 00a56a00 / VA 00a56a40: サブ形状で求めた点へ 4 成分のオフセットを加える。
pub fn support_offset4(sub: &mut dyn FnMut(&mut V4), offset: &V4, v: &mut V4) {
    sub(v);
    v.x += offset.x;
    v.y += offset.y;
    v.z += offset.z;
    v.w += offset.w;
}

/// VA 00a56a80: ソース頂点列の各要素へオフセットを加えて out へ書く。
pub fn get_data_offset(src: &[V4], offset: &V4, out: &mut [V4]) {
    for i in 0..src.len() {
        out[i].x = src[i].x + offset.x;
        out[i].y = src[i].y + offset.y;
        out[i].z = src[i].z + offset.z;
        out[i].w = src[i].w + offset.w;
    }
}

/// VA 00a56ba0 (コンストラクタ骨格): スケールと stride=0xc を設定し、
/// 参照フラグがあれば参照数を増やし、オフセットの w は最後に 0 へ戻す。
pub fn translate_shape_new(
    scale: f32,
    ref_flag: i32,
    refs: &mut i32,
    position: &V4,
) -> (f32, i32, V4) {
    if ref_flag != 0 {
        *refs += 1;
    }
    let mut offset = *position;
    offset.w = 0.0;
    (scale, 0xc, offset)
}

/// VA 00a56fa0: 3 点から外積方向を求め、4 点目との内積が正なら反転する。
/// 反転時の w はシーム値で受ける (バイナリ側定数)。
pub fn plane_normal(
    rows: &[[f32; 4]],
    p2: usize,
    p3: usize,
    p4: usize,
    out: &mut [f32; 4],
    flip_w: f32,
) {
    let a = &rows[p3];
    let b = &rows[p2];
    let f2 = b[2] * a[0] - a[2] * b[0];
    let f3 = b[0] * a[1] - b[1] * a[0];
    out[0] = a[2] * b[1] - b[2] * a[1];
    out[1] = f2;
    out[2] = f3;
    out[3] = 0.0;
    let d = &rows[p4];
    let dot = d[1] * f2 + d[0] * out[0] + d[2] * f3;
    if dot > 0.0 {
        out[0] = -out[0];
        out[1] = -f2;
        out[2] = -f3;
        out[3] = flip_w;
    }
}

/// VA 00a58130: 符号条件で分岐する角度変換。
pub fn angle_wrap(a: f32, b: f32) -> f32 {
    if a < 0.0 {
        2.0 - b
    } else if b > 0.0 {
        b
    } else {
        4.0 - b
    }
}

/// VA 00a58170 (HELD→下書き: 空関数のため): 何もしない。
pub fn noop() {}
