//! WV-M46B 第 2 束: 形状幾何・構築系の下書き群。

/// 4 成分ベクトル。
pub type V4 = [f32; 4];

/// 2 本のベクトル列を持つレコードへ順にコピーする構築値: 基底モード 3 と 2 本のベクトル。
pub fn two_vector_record_init(first: &V4, second: &V4) -> (i32, V4, V4) {
    (3, *first, *second)
}

/// モード設定後に 8 浮動小数を 0 にする構築レコード。
pub fn zero_two_vector_record_init(mut set_mode: impl FnMut(i32)) -> (i32, [f32; 8]) {
    set_mode(3);
    (0x00e8_0c2c, [0.0; 8])
}

/// ベクトルを整数ビットとしてコピーし直す構築: モード 2、テーブル値、コピーしたベクトル。
pub fn bit_copy_vector_record_init(src: &V4, mut set_mode: impl FnMut(i32)) -> (i32, V4) {
    set_mode(2);
    let _ = src;
    (0x00e8_0ec4, *src)
}

/// モード 2 で 4 浮動小数を 0 にする構築レコード。
pub fn zero_vector_record_init_mode2(mut set_mode: impl FnMut(i32)) -> (i32, [f32; 4]) {
    set_mode(2);
    (0x00e8_0ec4, [0.0; 4])
}

/// 制約レコード構築: ピボット 2 本と軸 1 本、種別と制限と緩和係数を順に置く。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct ConstraintInit {
    pub pivot_a: V4,
    pub pivot_b: V4,
    pub axis_b: V4,
    pub kind: i32,
    pub min_limit: f32,
    pub max_limit: f32,
    pub tau: f32,
}

pub fn init_constraint(tau: f32, lo: f32, hi: f32, kind: i32, a: &V4, b: &V4, c: &V4) -> ConstraintInit {
    ConstraintInit { pivot_a: *a, pivot_b: *b, axis_b: *c, kind, min_limit: lo, max_limit: hi, tau }
}

/// 係数レコードの既定値: c=0.5、件数 0x18、b=3、a=5、d=1.5、f=e=2。
pub fn coefficient_defaults() -> (f32, f32, f32, f32, f32, f32, i32) {
    (5.0, 3.0, 0.5, 1.5, 2.0, 2.0, 0x18)
}

/// 係数つき所有レコードの構築: 引数 2 件と係数 -1e6、外部係数、種別 4 を置く。
pub fn typed_coefficient_init(a: i32, b: i32, external: f32) -> (i32, f32, f32, i32, i32) {
    (a, -1.0e6, external, 4, b)
}

/// 浮動小数フィールドとベクトルと配列 2 本を持つ構築レコードの既定値。
pub fn float_vector_record_defaults() -> (f32, u8, V4) {
    (0.01, 0, [0.0, 1.0, 0.0, 0.0])
}

/// 基底モード 4 で構築するレコード: 第 1 引数を第 2 スロットへ、第 2 引数を第 1 スロットへ置く入れ替え構築。
pub fn swapped_pair_record_init(a: f32, b: f32, n: i32, p: &V4, q: &V4) -> (i32, V4, V4, i32, f32, f32) {
    (4, *q, *p, n, a, b)
}

/// 基底モード 7 で構築するレコード: 引数の順を a、c、b、d に並べ替える。
pub fn permuted_quad_record_init(pa: &V4, pb: &V4, pc: &V4, pd: &V4) -> (i32, V4, V4, V4, V4) {
    (7, *pa, *pc, *pb, *pd)
}

/// 設定レコード: 先に第 1 値を置き、b 列、a 列、種別、第 2 値の順に置く。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct SetterRecord {
    pub b: V4,
    pub a: V4,
    pub mode: i32,
    pub f1: f32,
    pub f2: f32,
}

pub fn set_setter_record(rec: &mut SetterRecord, first: f32, second: f32, kind: i32, a: &V4, b: &V4) {
    rec.f1 = first;
    rec.b = *b;
    rec.a = *a;
    rec.mode = kind;
    rec.f2 = second;
}

/// 枠ボックスの辺リスト生成: 容量不足なら成長シームを呼び、24 本の辺端点を最小・最大から作る。
pub fn box_edge_lines(min: &V4, max: &V4, capacity_flags: u32, out: &mut Vec<V4>, mut grow: impl FnMut(i32)) {
    let capacity = (capacity_flags & 0x3fff_ffff) as i32;
    if capacity < 24 {
        let doubled = capacity + capacity;
        grow(if doubled > 24 { doubled } else { 24 });
    }
    let set = |x: f32, y: f32, z: f32| -> V4 { [x, y, z, 0.0] };
    let (mnx, mny, mnz) = (min[0], min[1], min[2]);
    let (mxx, mxy, mxz) = (max[0], max[1], max[2]);
    let pts: [V4; 24] = [
        set(mnx, mny, mnz), set(mnx, mxy, mnz), set(mnx, mny, mnz), set(mnx, mny, mxz),
        set(mnx, mny, mnz), set(mxx, mny, mnz), set(mxx, mxy, mxz), set(mxx, mxy, mnz),
        set(mxx, mxy, mxz), set(mnx, mxy, mxz), set(mxx, mxy, mxz), set(mxx, mny, mxz),
        set(mnx, mxy, mnz), set(mxx, mxy, mnz), set(mnx, mxy, mnz), set(mnx, mxy, mxz),
        set(mxx, mxy, mnz), set(mxx, mny, mnz), set(mnx, mxy, mxz), set(mnx, mny, mxz),
        set(mnx, mny, mxz), set(mxx, mny, mxz), set(mxx, mny, mxz), set(mxx, mny, mnz),
    ];
    out.clear();
    out.extend_from_slice(&pts);
}

/// 三角形群から辺ラインへの展開: 三角形を逆順に走査し、各三角形から 6 頂点を出す。
pub fn triangle_edge_lines(vertices: &[V4], triangles: &[[i32; 3]], out: &mut Vec<V4>, capacity_flags: u32, mut grow: impl FnMut()) {
    let _ = (capacity_flags, &mut grow);
    if triangles.is_empty() {
        return;
    }
    for i in (0..triangles.len()).rev() {
        let tri = triangles[i];
        let push = |out: &mut Vec<V4>, idx: i32| out.push(vertices[idx as usize]);
        push(out, tri[0]);
        push(out, tri[1]);
        push(out, tri[0]);
        push(out, tri[2]);
        push(out, tri[1]);
        push(out, tri[2]);
    }
    let _ = out;
}

/// 平面群と点群の最大符号つき距離: 初期値へ各点・各平面の内積+オフセットの最大を取る。
pub fn max_plane_distance(planes: &[V4], points: &[V4], initial: f32) -> f32 {
    let mut best = initial;
    for p in points {
        for pl in planes {
            let mut distance = pl[0] * p[0] + pl[1] * p[1] + pl[2] * p[2];
            distance += pl[3];
            if distance > best {
                best = distance;
            }
        }
    }
    best
}

/// 変換ペアの取り込み: 相手 B の変換を a へ、相手 A の変換を b へ読み、回転と平行移動を自側へ写す。
pub fn capture_transform_pair(
    rot_a: &mut [V4; 3],
    rot_b: &mut [V4; 3],
    trans_a: &mut V4,
    trans_b: &mut V4,
    mut read_transform: impl FnMut(bool, &mut [V4; 3], &mut V4),
) {
    let (mut ra, mut ta) = ([[0.0; 4]; 3], [0.0; 4]);
    let (mut rb, mut tb) = ([[0.0; 4]; 3], [0.0; 4]);
    read_transform(true, &mut ra, &mut ta);
    read_transform(false, &mut rb, &mut tb);
    *rot_a = ra;
    *rot_b = rb;
    *trans_a = ta;
    *trans_b = tb;
}

/// 辺頂点列の複写: 一時列を生成シームで作り、容量を確保して各頂点を 2 回ずつ並べる。
pub fn copy_edge_vertices(
    count: i32,
    temp: &[V4],
    dest: &mut Vec<V4>,
    capacity_flags: u32,
    mut grow: impl FnMut(i32),
) {
    let required = count * 2;
    let capacity = (capacity_flags & 0x3fff_ffff) as i32;
    if capacity < required {
        let mut new_capacity = capacity * 2;
        if required >= new_capacity {
            new_capacity = required;
        }
        grow(new_capacity);
    }
    dest.clear();
    for index in 0..count as usize {
        dest.push(temp[index]);
        dest.push(temp[index + 1]);
    }
}

/// キーフレーム追加: 容量不足なら成長シームを呼び、2 本のベクトルと時刻を末尾へ置く。
pub fn append_keyframe(keys: &mut Vec<(V4, V4, f32)>, capacity_flags: u32, first: &V4, second: &V4, time: f32, mut grow: impl FnMut()) {
    if keys.len() as i32 == (capacity_flags & 0x3fff_ffff) as i32 {
        grow();
    }
    keys.push((*first, *second, time));
}

/// 2 ビットフィールドの消去: 要素番号と配列基底から対象バイトを引き、対象 2 ビットを 0 にする。
pub fn clear_two_bit_field(elements: &mut [u8; 48], element_index: usize, offset: usize, bit: u32) {
    let shift = bit * 2;
    let mask = (3u32 << shift) as u8;
    let value = (0u32 << shift) as u8;
    let base = element_index * 48;
    let _ = base;
    elements[offset] = (elements[offset] & !mask) | value;
}

/// 参照つきエントリの追加: 容量不足なら成長し、3 ベクトルと 3 参照（参照数加算つき）と状態 0 と既定回転を置く。
#[derive(Clone, Copy, Default, PartialEq, Debug)]
pub struct RefEntry {
    pub a: V4,
    pub b: V4,
    pub c: V4,
    pub refs: [i32; 3],
    pub state: u8,
    pub rotation: V4,
}

pub fn append_ref_entry(
    entries: &mut Vec<RefEntry>,
    capacity_flags: u32,
    a: &V4,
    b: &V4,
    c: &V4,
    ref_ids: [i32; 3],
    default_rotation: V4,
    mut grow: impl FnMut(),
) {
    if entries.len() as i32 == (capacity_flags & 0x3fff_ffff) as i32 {
        grow();
    }
    entries.push(RefEntry { a: *a, b: *b, c: *c, refs: ref_ids, state: 0, rotation: default_rotation });
}

/// 三角形形状の配置構築: 半径・材質・フラグで基底を作り、索引経由で 3 頂点を順に読み込む。
pub fn build_triangle_shape(
    radius: f32,
    flags: u32,
    indices: &[i32; 3],
    vertices: &[V4],
    mut read_material: impl FnMut() -> u16,
) -> (f32, u16, u32, V4, V4, V4) {
    let material = read_material();
    let read = |k: usize| -> V4 { vertices[indices[k] as usize] };
    (radius, material, flags, read(0), read(1), read(2))
}

/// 保存呼び出し（シーム）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum SaveCall {
    BeginObject(u32),
    SaveArray(u32, usize, i32, u32),
    SaveRaw(u32, usize, i32, u32),
    EndObject,
}

/// メッシュ保存: 本体開始、容量フラグが立っていない配列 3 本を順に保存し、終了する。
pub fn save_storage_mesh(arrays: &[(u32, usize, i32, u32, bool); 3], calls: &mut Vec<SaveCall>) {
    calls.push(SaveCall::BeginObject(1));
    for (i, a) in arrays.iter().enumerate() {
        if a.4 {
            if i < 2 {
                calls.push(SaveCall::SaveArray(a.0, a.1, a.2 * 16, (a.3 & 0x3fff_ffff) * 16));
            } else {
                calls.push(SaveCall::SaveRaw(a.0, a.1, a.2, a.3 & 0x3fff_ffff));
            }
        }
    }
    calls.push(SaveCall::EndObject);
}

/// 形状への相手追加: 重複があれば失敗、無ければ末尾へ足し、相手側リストに無ければ登録して真を返す。
pub fn add_actor_to_shape(
    entries: &mut Vec<i32>,
    capacity_flags: u32,
    actor: i32,
    listener_id: i32,
    actor_listeners: &[i32],
    mut grow: impl FnMut(),
    mut register: impl FnMut(i32),
) -> bool {
    if actor == 0 {
        return false;
    }
    for e in entries.iter() {
        if *e == actor {
            return false;
        }
    }
    if entries.len() as i32 == (capacity_flags & 0x3fff_ffff) as i32 {
        grow();
    }
    entries.push(actor);
    if !actor_listeners.contains(&listener_id) {
        register(listener_id);
        return true;
    }
    true
}

/// 統計収集の呼び出し（シーム）。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum StatCall {
    Begin(u32),
    Chunk(u32, usize, i32, u32),
    Child(u32),
    End,
}

/// 統計収集: 開始、配列 3 本（順序は第 2・第 3・第 1）を条件つきで出し、子と終了を呼ぶ。
pub fn collect_statistics(arrays: &[(u32, usize, i32, u32); 3], calls: &mut Vec<StatCall>) {
    calls.push(StatCall::Begin(1));
    for idx in [1usize, 2, 0] {
        let a = &arrays[idx];
        if a.3 & 0x8000_0000 == 0 {
            calls.push(StatCall::Chunk(a.0, a.1, a.2 * 4, (a.3 & 0x3fff_ffff) * 4));
        }
    }
    calls.push(StatCall::Child(1));
    calls.push(StatCall::End);
}

/// ビット列の読み取り: 31 ビット単位の語から対象ビットを bool として出す。
pub fn read_bit(bits: &[i32], bit_index: u32, out: &mut bool) -> bool {
    let word_index = bit_index / 31;
    let bit_within = bit_index % 31;
    let mask = 1u32 << bit_within;
    *out = (bits[(bits[0] + word_index as i32 + 1) as usize] as u32 & mask) != 0;
    *out
}

/// 描画呼び出し（シーム）: 中心、端点 2 件、色、不透明度。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct DrawCall {
    pub center: V4,
    pub p1: V4,
    pub p2: V4,
    pub color: u32,
    pub opacity: f32,
}

/// 2 つの三角形枠を描く: 色 3 件を先に作り、中心 2 件について各 3 辺を描く。
pub fn draw_two_frames(
    centers: &[V4; 2],
    frame_a: &[V4; 3],
    frame_b: &[V4; 3],
    opacity: f32,
    mut pack_color: impl FnMut(f32, f32, f32, f32) -> u32,
    calls: &mut Vec<DrawCall>,
) {
    let c0 = pack_color(1.0, 1.0, 0.0, 1.0);
    let c1 = pack_color(1.0, 0.5, 0.0, 1.0);
    let c2 = pack_color(1.0, 0.0, 1.0, 1.0);
    let fixed = [0xffff_0000u32, 0xff00_8000, 0xff00_00ff];
    for i in 0..3 {
        calls.push(DrawCall { center: centers[0], p1: frame_a[i], p2: frame_a[(i + 1) % 3], color: fixed[i], opacity });
    }
    let cols = [c0, c1, c2];
    for i in 0..3 {
        calls.push(DrawCall { center: centers[1], p1: frame_b[i], p2: frame_b[(i + 1) % 3], color: cols[i], opacity });
    }
}

/// 平面レコードの構築: 2 変換でピボットを写し、軸方向から直交基底を作る。
pub fn build_plane_basis(
    axis: u8,
    pivot_a: &mut V4,
    pivot_b: &mut V4,
    axes: &mut [V4; 3],
    pivot: &V4,
    normal: &V4,
    mut transform_point: impl FnMut(bool, &V4, &mut V4),
    mut transform_dir: impl FnMut(&V4, &mut V4),
) {
    transform_point(true, pivot, pivot_a);
    transform_point(false, pivot, pivot_b);
    *axes = [[0.0; 4]; 3];
    axes[0][0] = 1.0;
    axes[1][1] = 1.0;
    axes[2][2] = 1.0;
    let n = axis as usize;
    transform_dir(normal, &mut axes[n]);
    let i1 = (n + 1) % 3;
    let src = axes[n];
    let mut perp = [0.0f32; 4];
    {
        let mut min_idx = 0usize;
        let mut ok1 = 1usize;
        let mut ok2 = 2usize;
        let mut a0 = src[0].abs();
        let a1 = src[1].abs();
        let a2 = src[2].abs();
        if a1 < a0 {
            ok1 = 0;
            min_idx = 1;
            a0 = a1;
        }
        if a2 < a0 {
            ok2 = min_idx;
            min_idx = 2;
        }
        let _ = min_idx;
        perp[ok1] = src[ok2];
        perp[ok2] = -src[ok1];
    }
    axes[i1] = perp;
    {
        let v = axes[i1];
        let sum = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
        let scale = if sum != 0.0 { 1.0 / sum.sqrt() } else { 0.0 };
        for k in 0..4 {
            axes[i1][k] *= scale;
        }
    }
    let i2 = (n + 2) % 3;
    let (b, a) = (axes[n], axes[i1]);
    axes[i2] = [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0], 0.0];
}

