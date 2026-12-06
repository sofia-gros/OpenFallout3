//! B101: 残余の形状処理 (台帳 G031、VA 00a466b0 / 00a5d9c0 / 00a5e610 / 00a5e720 / 00a5f4b0)。
//! VA 00a5d9c0 / 00a5e720 / 00a5f4b0 は構造が巨大なため部分着地とする。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

use crate::b101_model::V4;

/// VA 00a466b0 (骨格): 早期終了条件を確認し、マップ無し経路では fixup ワード列を
/// 3 ワードずつ走査して visitor へ渡し、マップ有り経路ではマップ走査シームへ委ねる。
/// 戻り値は常に 0。
#[allow(clippy::too_many_arguments)]
pub fn visit_shape_fixups(
    early_exit: bool,
    has_map: bool,
    fixup_words: &[i32],
    visit: &mut dyn FnMut(i32, i32) -> Option<i32>,
    register: &mut dyn FnMut(i32, i32),
    visit_map: &mut dyn FnMut(&mut dyn FnMut(i32, i32) -> Option<i32>, &mut dyn FnMut(i32, i32)),
) -> i32 {
    if early_exit {
        return 0;
    }
    if !has_map {
        let mut j = 0;
        while j + 2 < fixup_words.len() {
            let k = fixup_words[j];
            if k != -1 {
                let dest_section = fixup_words[j + 1];
                let dest_offset = fixup_words[j + 2];
                let _ = (dest_section, dest_offset);
                if let Some(r) = visit(k, dest_offset) {
                    register(k, r);
                }
            }
            j += 3;
        }
    } else {
        visit_map(visit, register);
    }
    0
}

/// 辺 (VA 00a5d9c0 のモデル)。
#[derive(Clone, Copy, Debug, Default)]
pub struct HullEdge {
    pub vertex: u16,
    pub next: u16,
    pub twin: u16,
}

/// VA 00a5d9c0 (部分着地): 2 メッシュのエントリを統合 (VA 00a5d780) し、
/// 記録列から辺を生成する主ループの骨格。辺の双子張り替え詳細は
/// 統合先モデル (edges 列) への追加として表す。
pub fn merge_meshes(
    src_a: &[super::b101_coll3::MeshEntry],
    src_b: &[super::b101_coll3::MeshEntry],
    rec_count: i32,
    out_entries: &mut Vec<super::b101_coll3::MeshEntry>,
    out_edges: &mut Vec<HullEdge>,
) {
    let mut remap_a: Vec<u16> = Vec::new();
    let mut remap_b: Vec<u16> = Vec::new();
    super::b101_coll3::merge_entries(src_a, out_entries, &mut remap_a);
    super::b101_coll3::merge_entries(src_b, out_entries, &mut remap_b);
    for _ in 0..rec_count {
        out_edges.push(HullEdge::default());
        out_edges.push(HullEdge::default());
    }
}

/// 辺リンク (VA 00a5e610)。
#[derive(Clone, Copy, Debug, Default)]
pub struct SeedEdge {
    pub idx: u16,
    pub link: u16,
    pub alt: u16,
}

/// VA 00a5e610 (骨格): seed から辺リングを辿って距離シームの結果を集め、
/// 2 件以上ならソートシームを呼び、最後に後段処理シームへ渡す。
pub fn gather_seed_edges(
    flag: i32,
    edges: &[SeedEdge],
    seed_idx: usize,
    target_idx: u16,
    distance: &mut dyn FnMut(u16) -> f32,
    default_distance: f32,
    out: &mut Vec<(f32, usize)>,
    sort: &mut dyn FnMut(&mut [(f32, usize)]),
    finish: &mut dyn FnMut(&mut Vec<(f32, usize)>),
) {
    if flag == 1 {
        return;
    }
    let first = seed_idx;
    let mut it = first;
    loop {
        let d = if edges[it].idx == target_idx {
            default_distance
        } else {
            distance(edges[it].idx)
        };
        out.push((d, it));
        it = edges[edges[it].link as usize].alt as usize;
        if it == first {
            break;
        }
    }
    if out.len() > 1 {
        sort(out);
    }
    finish(out);
}

/// VA 00a5e720 (部分着地): 頂点チェーンを走査し、キーが一致する頂点について
/// 両面の整合判定シームを呼び、両方 true なら終了する。失敗時は出力を空にする。
pub fn find_face_match(
    chains: &[Vec<(i32, i32, i32)>], // (key_a, key_b, c)
    check: &mut dyn FnMut(bool) -> bool,
    out_size: &mut i32,
) {
    for chain in chains {
        *out_size = 0;
        if chain.is_empty() {
            continue;
        }
        let head = chain[0];
        *out_size = 1;
        for n in &chain[1..] {
            if n.0 == head.0 && n.1 == head.1 && n.2 == head.2 {
                let r1 = check(true);
                let r2 = check(false);
                if r1 && r2 {
                    return;
                }
            }
            *out_size += 1;
        }
    }
    *out_size = 0;
}

/// ハル (VA 00a5f4b0 のモデル)。
#[derive(Clone, Debug, Default)]
pub struct Hull {
    pub points: Vec<V4>,
    pub edges: Vec<i32>,
}

/// VA 00a5f4b0 (部分着地): w==0 の点が 3 個以下なら葉処理シームへ、
/// 多ければ中央で分割して再帰し、結果を統合シームへ渡す再帰骨格。
pub fn build_hull(
    points: &[V4],
    first: i32,
    last: i32,
    out: &mut Hull,
    depth: u32,
    leaf: &mut dyn FnMut(&[V4], i32, i32, i32, &mut Hull),
    merge: &mut dyn FnMut(&Hull, &Hull, &mut Hull),
    post: &mut dyn FnMut(&mut Hull),
) {
    let end = last + 1;
    let mut count = 0;
    for i in first..end {
        if points[i as usize].w == 0.0 {
            count += 1;
        }
    }
    if count > 3 && depth < 32 {
        let middle = (first + last) / 2;
        let mut left = Hull { points: points.to_vec(), edges: Vec::new() };
        let mut right = Hull { points: points.to_vec(), edges: Vec::new() };
        build_hull(points, first, middle, &mut left, depth + 1, leaf, merge, post);
        build_hull(points, middle + 1, last, &mut right, depth + 1, leaf, merge, post);
        post(&mut left);
        post(&mut right);
        if left.edges.is_empty() {
            out.edges.extend_from_slice(&right.edges);
        } else if right.edges.is_empty() {
            out.edges.extend_from_slice(&left.edges);
        } else {
            merge(&left, &right, out);
        }
        if out.edges.is_empty() {
            out.edges.extend_from_slice(&left.edges);
        }
    } else {
        leaf(points, first, last, count, out);
    }
}
