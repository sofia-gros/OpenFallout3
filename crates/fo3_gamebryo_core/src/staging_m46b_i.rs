//! WV-M46B 第 3 束: 資源構築・流れ書き出し・経路拘束の下書き群。

/// 4 成分ベクトル。
pub type V4 = [f32; 4];

/// 参照配列の複写代入: 容量不足なら解放シームと確保シームを呼び、要素を順に写す。
pub fn copy_ptr_array(
    dest: &mut Vec<usize>,
    dest_capacity_flags: &mut u32,
    source: &[usize],
    mut free_old: impl FnMut(i32),
    mut alloc_new: impl FnMut(i32),
) {
    let capacity = (*dest_capacity_flags & 0x3fff_ffff) as i32;
    if capacity < source.len() as i32 {
        if *dest_capacity_flags & 0x8000_0000 == 0 {
            free_old(capacity * 4);
        }
        alloc_new(source.len() as i32 * 4);
        *dest_capacity_flags = (*dest_capacity_flags & 0x4000_0000) | source.len() as u32;
    }
    dest.clear();
    dest.extend_from_slice(source);
}

/// 資源ホルダ構築: 配列 3 本を初期化し、文脈を組み立てて構築シームを呼び、後片付けの後に参照配列を写す。
pub fn build_resource_holder(
    source: &[usize],
    dest: &mut Vec<usize>,
    dest_capacity_flags: &mut u32,
    timer_value: u64,
    scale_constant: f64,
    mut init_sub: impl FnMut(&mut [i32; 4]),
    mut prepare_context: impl FnMut(i32),
    mut build: impl FnMut(f32, f32),
    mut cleanup: impl FnMut(),
    mut free_old: impl FnMut(i32),
    mut alloc_new: impl FnMut(i32),
) -> (u32, u32) {
    let mut sub = [0i32; 4];
    init_sub(&mut sub);
    sub[0] = 0;
    sub[3] = 0;
    sub[1] = 0;
    sub[2] = 1;
    let scale = (scale_constant / timer_value as f64) as f32;
    let weight = 1.0f32;
    prepare_context(1);
    build(scale, weight);
    cleanup();
    copy_ptr_array(dest, dest_capacity_flags, source, free_old, alloc_new);
    (0x00e8_6de8, 0x00e8_6dc8)
}

/// バイト流れバッファ。
#[derive(Clone, Default, PartialEq, Debug)]
pub struct StreamBuf {
    pub data: Vec<u8>,
    pub size: i32,
    pub capacity_flags: u32,
}

impl StreamBuf {
    pub fn capacity(&self) -> i32 {
        (self.capacity_flags & 0x3fff_ffff) as i32
    }
}

/// 追記位置の確保: 空でなければ末尾、空なら必要に応じて成長し、総量ぶんへサイズを進める。
pub fn stream_reserve(buf: &mut StreamBuf, extra: i32, mut grow_one: impl FnMut(), mut realloc: impl FnMut(i32)) -> usize {
    let result: usize;
    if buf.size > 0 {
        result = buf.size as usize;
    } else {
        if buf.size == buf.capacity() {
            grow_one();
        }
        result = buf.size as usize;
        buf.size += 1;
        if buf.capacity() < 0 {
            let n = buf.capacity() * 2;
            realloc(if n > 0 { n } else { 0 });
        }
        buf.size = 0;
    }
    let total = buf.size + extra + 6;
    if buf.capacity() < total {
        let n = buf.capacity() * 2;
        realloc(if total >= n { total } else { n });
    }
    if buf.data.len() < total as usize {
        buf.data.resize(total as usize, 0);
    }
    buf.size = total;
    result
}

/// 名前つきレコードの流れ書き出し（種別 0x43）: 条件を満たすときだけヘッダと名前を書く。
pub fn stream_write_named(
    buf: &mut StreamBuf,
    unk0c: i32,
    unk20: u32,
    name: Option<&[u8]>,
    mask: u32,
    a4: u32,
    a5: i32,
    mut slot_value: impl FnMut(i32) -> i32,
    grow_one: impl FnMut(),
    realloc: impl FnMut(i32),
) {
    let masked = (buf.capacity_flags & 0x3fff_ffff) as i32;
    if masked <= unk0c + 0x46 {
        return;
    }
    if unk20 & mask == 0 {
        return;
    }
    if a4 == 0 && a5 == 0 {
        return;
    }
    let mut len = 0i32;
    let mut pad = 0i32;
    if let Some(n) = name {
        len = n.len() as i32 + 1;
        pad = len % 2;
    }
    let total = pad + len;
    let off = stream_reserve(buf, total, grow_one, realloc);
    buf.data[off] = 0x43;
    buf.data[off + 1] = (len + pad) as u8;
    buf.data[off + 2..off + 4].copy_from_slice(&(a4 as u16).to_le_bytes());
    let v = if a5 == 0 { 0 } else { slot_value(a5) };
    buf.data[off + 4..off + 6].copy_from_slice(&(v as u16).to_le_bytes());
    if len <= 0 {
        return;
    }
    let n = name.unwrap();
    buf.data[off + 6..off + 6 + n.len()].copy_from_slice(n);
    buf.data[off + 6 + n.len()] = 0;
    if pad != 0 {
        buf.data[off + len as usize + 6] = 0;
    }
}

/// タイマーつきレコードの流れ書き出し（種別 0x50）: 登録済みタイマーを有効化して書き出し、最後に接続と排出を行う。
pub fn stream_write_timed(
    buf: &mut StreamBuf,
    unk0c: i32,
    unk20: u32,
    name: Option<&[u8]>,
    mask: u32,
    timer_id: Option<u16>,
    mut timer_contains: impl FnMut(u16) -> bool,
    mut timer_insert: impl FnMut(u16),
    mut slot_value: impl FnMut(i32) -> i32,
    mut attach: impl FnMut(),
    mut flush: impl FnMut(),
    grow_one: impl FnMut(),
    realloc: impl FnMut(i32),
) {
    let masked = (buf.capacity_flags & 0x3fff_ffff) as i32;
    if masked <= unk0c + 0x46 {
        return;
    }
    let Some(tid) = timer_id else {
        return;
    };
    if timer_contains(tid) {
        return;
    }
    timer_insert(tid);
    let mut id = (tid & 0x7fff) as i32;
    if unk20 & mask == 0 {
        id = 0;
    }
    let mut len = 0i32;
    let mut pad = 0i32;
    if let Some(n) = name {
        len = n.len() as i32 + 1;
        pad = len % 2;
    }
    let total = pad + len;
    let off = stream_reserve(buf, total, grow_one, realloc);
    buf.data[off] = 0x50;
    buf.data[off + 1] = (len as u8).wrapping_add(pad as u8);
    buf.data[off + 2..off + 4].copy_from_slice(&(id as u16).to_le_bytes());
    let v = if id == 0 { 0 } else { slot_value(id) };
    buf.data[off + 4..off + 6].copy_from_slice(&(v as u16).to_le_bytes());
    if len > 0 {
        let n = name.unwrap();
        buf.data[off + 6..off + 6 + n.len()].copy_from_slice(n);
        buf.data[off + 6 + n.len()] = 0;
        if pad != 0 {
            buf.data[off + len as usize + 6] = 0;
        }
    }
    attach();
    flush();
}

/// 経路拘束の行。
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum PathRow {
    Event(i32),
    Friction { direction: V4, pivot: V4, max_force: f32 },
    Linear { pivot_a: V4, pivot_b: V4, dof: V4 },
    Angular { zero_axis_a: V4, dof: V4, perp_b: V4 },
    Limit { pivot_a: V4, pivot_b: V4, min: f32, max: f32, dof: V4 },
}

fn neg4(v: &V4) -> V4 {
    [-v[0], -v[1], -v[2], -v[3]]
}

fn cross4(a: &V4, b: &V4) -> V4 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0], 0.0]
}

/// 経路拘束の行生成: イベント記録の後、経路座標での最近点と接線を求め、摩擦・線形・角度・制限の行を順に出す。
#[allow(clippy::too_many_arguments)]
pub fn build_point_to_path_rows(
    orientation_type: i8,
    max_friction: f32,
    is_closed_loop: bool,
    body_translation: V4,
    body_col0: V4,
    body_col1: V4,
    body_col2: V4,
    mut compose: impl FnMut(bool, &mut [V4; 4]),
    mut point_to_local: impl FnMut(&V4, &mut V4),
    mut nearest_point: impl FnMut(f32, &V4, &mut V4) -> f32,
    mut tangent_at: impl FnMut(f32, &mut V4),
    mut binormal_at: impl FnMut(f32, &mut V4),
    mut length_from_start: impl FnMut(f32) -> f32,
    mut path_start_param: impl FnMut() -> f32,
    mut path_end_param: impl FnMut() -> f32,
    mut transform_point: impl FnMut(bool, &V4, &mut V4),
    mut transform_dir: impl FnMut(bool, &V4, &mut V4),
    initial_param: f32,
    mut emit: impl FnMut(PathRow),
) {
    emit(PathRow::Event(8));
    let mut path_to_world = [[0.0; 4]; 4];
    compose(true, &mut path_to_world);
    let mut body_to_world = [[0.0; 4]; 4];
    compose(false, &mut body_to_world);
    let _ = (path_to_world, body_to_world);
    let mut pivot_local = [0.0; 4];
    point_to_local(&body_translation, &mut pivot_local);
    let mut param = initial_param;
    let mut nearest = pivot_local;
    param = nearest_point(param, &pivot_local, &mut nearest);
    pivot_local = nearest;
    let mut path_point_ws = [0.0; 4];
    transform_point(true, &pivot_local, &mut path_point_ws);
    let mut tangent_local = [0.0; 4];
    tangent_at(param, &mut tangent_local);
    let mut tangent_ws = [0.0; 4];
    transform_dir(true, &tangent_local, &mut tangent_ws);
    // 接線に垂直な第 1 方向: 最小成分軸との外積方向を作って正規化する。
    let mut perp1 = [0.0f32; 4];
    {
        let mut min_idx = 0usize;
        let mut ok1 = 1usize;
        let mut ok2 = 2usize;
        let mut a0 = tangent_ws[0].abs();
        let a1 = tangent_ws[1].abs();
        let a2 = tangent_ws[2].abs();
        if a1 < a0 {
            ok1 = 0;
            min_idx = 1;
            a0 = a1;
        }
        if a2 < a0 {
            ok2 = min_idx;
        }
        perp1[ok1] = tangent_ws[ok2];
        perp1[ok2] = -tangent_ws[ok1];
        let sum = perp1[0] * perp1[0] + perp1[1] * perp1[1] + perp1[2] * perp1[2];
        let scale = if sum != 0.0 { 1.0 / sum.sqrt() } else { 0.0 };
        for k in 0..4 {
            perp1[k] *= scale;
        }
    }
    let perp2 = cross4(&tangent_ws, &perp1);
    let distance = -length_from_start(param);
    let mut pivot_on_axis = [0.0; 4];
    for k in 0..4 {
        pivot_on_axis[k] = body_translation[k] + tangent_ws[k] * distance;
    }
    if max_friction > 0.0 {
        emit(PathRow::Friction { direction: tangent_ws, pivot: pivot_on_axis, max_force: max_friction });
    }
    emit(PathRow::Linear { pivot_a: body_translation, pivot_b: path_point_ws, dof: perp1 });
    emit(PathRow::Linear { pivot_a: body_translation, pivot_b: path_point_ws, dof: perp2 });
    if 1 < orientation_type {
        emit(PathRow::Angular { zero_axis_a: tangent_ws, dof: body_col2, perp_b: body_col1 });
        emit(PathRow::Angular { zero_axis_a: tangent_ws, dof: body_col1, perp_b: neg4(&body_col2) });
        if orientation_type == 3 {
            let mut binormal = [0.0; 4];
            binormal_at(param, &mut binormal);
            let mut binormal_ws = [0.0; 4];
            transform_dir(false, &binormal, &mut binormal_ws);
            emit(PathRow::Angular { zero_axis_a: body_col2, dof: neg4(&binormal_ws), perp_b: body_col0 });
        }
    }
    if !is_closed_loop {
        let start = path_start_param();
        let min = length_from_start(start);
        let end = path_end_param();
        let max = length_from_start(end);
        emit(PathRow::Limit { pivot_a: body_translation, pivot_b: pivot_on_axis, min, max, dof: tangent_ws });
    }
}
