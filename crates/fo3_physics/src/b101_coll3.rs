//! B101: 凸形状・接触・ハル群 (台帳 G031、VA 00a58840〜00a5f4b0)。
//! 未モデル化 callee は名前つきシームとして分離した。
//! VA 00a5d9c0 / 00a5e720 / 00a5f4b0 は構造が巨大なため部分着地とする。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_model::{HkArr, V4};

/// VA 00a58840: 2 組の辺ペアが「同じ始点・異なる終点」であり、両組の評価が
/// 受理される場合に true。
pub fn edges_accepted(
    same_start_diff_end: &mut dyn FnMut(i32, i32) -> bool,
    evaluate: &mut dyn FnMut(i32, i32) -> bool,
    pairs: (i32, i32, i32, i32),
) -> bool {
    let first = same_start_diff_end(pairs.0, pairs.1);
    let second = same_start_diff_end(pairs.2, pairs.3);
    let mut result = first && second;
    if result {
        let group_d = evaluate(pairs.0, pairs.3);
        let group_b = evaluate(pairs.0, pairs.1);
        result = group_d && group_b;
    }
    result
}

/// VA 00a58b30: 点群の成分ごとの最小/最大を求める。空なら何もしない。
pub fn compute_bounds(points: &[V4], bounds: &mut (V4, V4)) {
    if points.is_empty() {
        return;
    }
    bounds.0 = points[0];
    bounds.1 = points[0];
    for p in points {
        bounds.0.x = bounds.0.x.min(p.x);
        bounds.1.x = bounds.1.x.max(p.x);
        bounds.0.y = bounds.0.y.min(p.y);
        bounds.1.y = bounds.1.y.max(p.y);
        bounds.0.z = bounds.0.z.min(p.z);
        bounds.1.z = bounds.1.z.max(p.z);
    }
}

/// VA 00a59d00: w==0.0 の要素だけを前方へ詰め、size を更新する。
/// 容量不足時の拡張はモデル配列の grow が担う。
pub fn compact_zero_w(arr: &mut HkArr<V4>) {
    let mut write = 0usize;
    for read in 0..arr.data.len() {
        if arr.data[read].w == 0.0 {
            let v = arr.data[read];
            arr.data[write] = v;
            write += 1;
        }
    }
    arr.data.truncate(write);
}

/// 候補 (VA 00a5a1f0)。
#[derive(Clone, Copy, Debug)]
pub struct Candidate {
    pub node: i32,
    pub score: f32,
}

/// 結果 (VA 00a5a1f0)。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MergeResult {
    pub left: i32,
    pub right: i32,
    pub tag: i32,
    pub score: f32,
}

/// VA 00a5a1f0: 基準スコアとの差が閾値を超えた候補で打ち切り、同キーの結果は
/// スコアが大きい方で置換するマージを 2 リスト分行う。
#[allow(clippy::too_many_arguments)]
pub fn merge_candidates(
    threshold: f32,
    pair_left: i32,
    pair_right: i32,
    pair_tag: i32,
    base_score: f32,
    first: &[Candidate],
    second: &[Candidate],
    baseline: &mut dyn FnMut() -> f32,
    output: &mut Vec<MergeResult>,
) {
    let base = baseline();
    for c in first {
        let delta = c.score - base;
        if delta > threshold {
            break;
        }
        let value = MergeResult { left: c.node, right: pair_right, tag: pair_tag, score: delta + base_score };
        merge_one(output, value);
    }
    for c in second {
        let delta = c.score - base;
        if delta > threshold {
            break;
        }
        let value = MergeResult { left: pair_left, right: c.node, tag: pair_tag, score: delta + base_score };
        merge_one(output, value);
    }
}

fn merge_one(output: &mut Vec<MergeResult>, value: MergeResult) {
    for e in output.iter_mut() {
        if e.left == value.left && e.right == value.right && e.tag == value.tag {
            if e.score < value.score {
                *e = value;
            }
            return;
        }
    }
    output.push(value);
}

/// 三角形 (VA 00a5d5d0)。
#[derive(Clone, Copy, Debug, Default)]
pub struct Tri {
    pub a: u16,
    pub b: u16,
    pub c: u16,
}

/// VA 00a5d5d0: 三角形が使う頂点の w を 2.0 にし、使用頂点だけを前方へ詰めて
/// remap を作り、三角形の a を remap で書き換え、最後に使う頂点の w を 0 に戻す。
pub fn compact_used_verts(tris: &mut [Tri], verts: &mut HkArr<V4>) {
    for t in tris.iter() {
        verts.data[t.a as usize].w = 2.0;
    }
    let mut remap: Vec<i32> = vec![0; verts.data.len()];
    let mut count = 0usize;
    for j in 0..verts.data.len() {
        if verts.data[j].w == 2.0 {
            let v = verts.data[j];
            verts.data[count] = v;
            remap[j] = count as i32;
            count += 1;
        } else {
            remap[j] = -1;
        }
    }
    verts.data.truncate(count);
    for t in tris.iter_mut() {
        t.a = remap[t.a as usize] as u16;
    }
    for t in tris.iter() {
        verts.data[t.a as usize].w = 0.0;
    }
}

/// エントリ (VA 00a5d780)。
#[derive(Clone, Copy, Debug, Default)]
pub struct MeshEntry {
    pub ty: i32,
    pub u2: u16,
    pub u4: u16,
}

/// VA 00a5d780: type 1/2 のエントリだけを dst へ移し remap を作り、
/// 追加分の u2/u4 を remap で書き換える。
pub fn merge_entries(
    src: &[MeshEntry],
    dst: &mut Vec<MeshEntry>,
    remap: &mut Vec<u16>,
) {
    remap.clear();
    remap.resize(src.len(), 0);
    let old_size = dst.len();
    for (i, e) in src.iter().enumerate() {
        if e.ty == 1 || e.ty == 2 {
            remap[i] = dst.len() as u16;
            dst.push(*e);
        } else {
            remap[i] = 0xffff;
        }
    }
    for j in old_size..dst.len() {
        dst[j].u2 = remap[dst[j].u2 as usize];
        dst[j].u4 = remap[dst[j].u4 as usize];
    }
}

/// VA 00a5d870: 条件を満たすノード組から三角形を生成して追加する。
pub fn build_triangles(
    nodes: &[(i32, i32, i32)], // (v0, unk, v2 相当)
    out: &mut Vec<(u16, i32, i32)>,
) {
    for (i, e) in nodes.iter().enumerate() {
        let d = e.1 as usize;
        if i >= d {
            continue;
        }
        let ee = nodes[d].2 as usize;
        if i >= ee {
            continue;
        }
        let t = (e.0 as u16, nodes[d].0, nodes[ee].0);
        out.push(t);
    }
}

/// VA 00a5de20: サンプル列の先頭区間 (param 差が閾値未満) を集めて処理シームへ
/// 渡し、サンプル列を先頭 1 件へ切り詰める。
pub fn process_sample_window(
    threshold: f32,
    samples: &mut Vec<(f32, i32)>,
    process: &mut dyn FnMut(&[(f32, i32)]),
) {
    if samples.len() <= 1 {
        return;
    }
    if !((samples[1].0 - samples[0].0) < threshold) {
        return;
    }
    let base_t = samples[0].0;
    let mut collected: Vec<(f32, i32)> = Vec::new();
    for elem in samples.iter() {
        if (elem.0 - base_t) > threshold {
            break;
        }
        collected.push(*elem);
    }
    process(&collected);
    if !collected.is_empty() {
        samples[0] = collected[0];
        samples[0].0 = base_t;
    }
    samples.truncate(1);
}

/// VA 00a5dfc0: 両配列が 1 件ずつの場合のみ、選択された組について
/// 距離差が閾値未満なら接触処理シームを呼び、元データの距離を半減する。
/// 半減定数はシーム値で受ける。
#[allow(clippy::too_many_arguments)]
pub fn merge_contact_pair(
    threshold: f32,
    first: &mut [(i32, f32)],
    second: &mut [(i32, f32)],
    key: u16,
    selector_matches: bool,
    use_alternate: bool,
    half: f32,
    process: &mut dyn FnMut(f32, bool),
) {
    if first.len() != 1 || second.len() != 1 {
        return;
    }
    let mut selected_alternate = false;
    if use_alternate && key != 0xffff && selector_matches {
        selected_alternate = true;
    }
    let a = first[0];
    let b = second[0];
    let difference = (a.1 - b.1).abs();
    if difference < threshold {
        process(b.1, selected_alternate);
        if process_pair_key(first[0].0) != a.0 {
            second[0].1 *= half;
        } else {
            first[0].1 *= half;
        }
    }
}

fn process_pair_key(k: i32) -> i32 {
    k
}

/// ノード (VA 00a5e110 / 00a5e290 のインデックスモデル)。
#[derive(Clone, Copy, Debug, Default)]
pub struct LinkNode {
    pub w02: u16,
    pub w04: u16,
    pub w06: u16,
}

/// VA 00a5e110: リングを辿ってタグを書き込み、未マークの参照先を積む走査。
/// タグ不一致 (種別 1/3) があれば false。書き込み規則はトレース通り。
pub fn tag_ring(nodes: &mut [LinkNode], first: usize, tag: u16) -> bool {
    let mut list: Vec<usize> = vec![first];
    while let Some(start) = list.pop() {
        let mut cur = start;
        loop {
            cur = nodes[cur].w04 as usize;
            let t = nodes[cur].w06;
            match t {
                1 | 3 => {
                    if t != tag {
                        return false;
                    }
                }
                2 => {
                    if tag == 3 {
                        // after_write: 書き込まない
                    } else {
                        nodes[cur].w06 = tag;
                    }
                }
                _ => {
                    nodes[cur].w06 = tag;
                }
            }
            if cur == start {
                break;
            }
        }
        let mut walker = start;
        loop {
            walker = nodes[walker].w04 as usize;
            let ref_node = nodes[walker].w02 as usize;
            if nodes[ref_node].w06 == 0 {
                list.push(ref_node);
            }
            if walker == start {
                break;
            }
        }
    }
    true
}

/// VA 00a5e290 (骨格): ペア列を逆順に走査する 3 段のマーク付けで整合を判定する。
/// 内部の tag_ring (VA 00a5e110) をそのまま使う。
pub fn check_pair_orientation(
    nodes: &mut [LinkNode],
    pairs: &[(usize, usize)],
    forward: bool,
) -> bool {
    for n in nodes.iter_mut() {
        n.w06 = 0;
    }
    if pairs.is_empty() {
        return true;
    }
    let pick = |p: &(usize, usize)| if forward { p.0 } else { p.1 };
    let mut marked = 0;
    let mut previous = pick(&pairs[0]);
    for i in (0..pairs.len()).rev() {
        let current = pick(&pairs[i]);
        if current == previous {
            continue;
        }
        marked += 1;
        previous = current;
        let entry = if forward { nodes[current].w02 as usize } else { current };
        if nodes[entry].w06 == 3 {
            return false;
        }
        nodes[entry].w06 = 3;
    }
    if marked == 0 {
        return true;
    }
    let mut previous = pick(&pairs[0]);
    for i in (0..pairs.len()).rev() {
        let current = pick(&pairs[i]);
        if current == previous {
            continue;
        }
        previous = current;
        let entry = if forward { current } else { nodes[current].w02 as usize };
        match nodes[entry].w06 {
            0 => nodes[entry].w06 = 1,
            1 => return false,
            3 => nodes[entry].w06 = 2,
            _ => {}
        }
    }
    let mut valid = true;
    let mut previous = pick(&pairs[0]);
    for i in (0..pairs.len()).rev() {
        let current = pick(&pairs[i]);
        if current == previous {
            continue;
        }
        previous = current;
        let entry = if forward { current } else { nodes[current].w02 as usize };
        if nodes[entry].w06 == 1 {
            let ok = tag_ring(nodes, entry, 1);
            valid = valid && ok;
        }
        let linked = nodes[entry].w02 as usize;
        if nodes[linked].w06 == 3 {
            let ok = tag_ring(nodes, linked, 3);
            valid = valid && ok;
        }
    }
    for n in nodes.iter() {
        valid = valid && n.w06 != 0;
    }
    valid
}
