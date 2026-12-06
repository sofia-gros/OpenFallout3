//! B061 テスト (fo3_gamebryo_core 側)。期待値は台帳トレースの定数・式から独立に計算したリテラル。

use crate::b061_hull_g352::*;
use crate::b061_index_g352::*;
use crate::b061_staging_g351::*;

fn approx(a: f32, b: f32) -> bool {
    (a - b).abs() < 1e-5
}

#[test]
fn state_flags_and_patch() {
    let mut d = [0u8; 0x20];
    d[0x0c] = 0x14;
    d[0x0d] = 2;
    patch_type_bytes(&mut d);
    assert_eq!(d[0x0c], 0x1d);
    assert_eq!(d[0x0d], 0);
    let mut s = [0u8; 0x20];
    s[0x0c] = 0x13;
    s[0x0d] = 0x18;
    s[0x10] = 0x38; // flags 0x08|0x10|0x20
    update_state_flags(&mut s);
    assert_eq!(s[0x0c], 0x18);
    assert_eq!(s[0x0d], 8); // 最後の分岐が勝つ
    assert_eq!(u16::from_le_bytes([s[0x10], s[0x11]]), 0x0400);
}

#[test]
fn expired_entries() {
    let mut e = vec![
        Some(TimedEntry { time: 5.0 }),
        Some(TimedEntry { time: 1.0 }),
        Some(TimedEntry { time: 0.5 }),
    ];
    let (count, last) = remove_expired_entries(&mut e, 3, 2.0);
    assert_eq!(count, 1);
    assert_eq!(last.unwrap().time, 1.0);
    assert!(e[0].is_some());
}

#[test]
fn search_and_lookup() {
    let nodes = [
        ListNode { next: 1, key: 5, value: 50, field: 3, floats: [0.0; 4] },
        ListNode { next: usize::MAX, key: 7, value: 70, field: 9, floats: [0.0; 4] },
    ];
    let f = linked_list_lookup(&nodes, 0);
    assert_eq!(f(7), 70);
    assert_eq!(f(99), 0);
    assert_eq!(max_field_plus_one(&nodes, 0), 10);
    assert_eq!(float_approx_equal(1.0, 1.05, 0.1), 1);
    assert_eq!(float_approx_equal(1.0, 1.5, 0.1), 0);
    let items = [
        SearchItem { item_type: 1, key: 1.0, fields: [0.5; 8] },
        SearchItem { item_type: 1, key: 2.0, fields: [0.5; 8] },
        SearchItem { item_type: 1, key: 3.0, fields: [0.5; 8] },
        SearchItem { item_type: 1, key: 4.0, fields: [0.5; 8] },
    ];
    assert_eq!(search_container(&items, 2.2, 0), Some(1));
    assert_eq!(search_container(&items, 0.5, 0), None);
}

#[test]
fn accumulator_and_max_dot() {
    let mut a = Accumulator { floats: [1.0; 8], shorts: [0xffff; 8] };
    let b = Accumulator { floats: [0.5; 8], shorts: [2; 8] };
    accumulate(&mut a, &b);
    assert!(approx(a.floats[0], 1.5));
    assert_eq!(a.shorts[0], 1); // ラップ
    let nodes = [[1.0, 0.0, 0.0, 0.0], [0.0, 2.0, 0.0, 0.0], [0.0, 0.0, 0.5, 0.0]];
    let (out, best) = max_dot_node(&nodes, [0.0, 1.0, 0.0, 0.0]);
    assert!(approx(best, 2.0));
    assert_eq!(out[3].to_bits(), 1 | 0x3f00_0000);
    let (code, stored) = classify_vertices_by_plane(&[-1.0, 0.001, 2.0], 0.01);
    assert_eq!(code, 3);
    assert!(approx(stored[1], 0.0));
}

#[test]
fn index_sequences() {
    assert_eq!(primitive_step(4), 3);
    assert_eq!(primitive_step(9), 0);
    assert_eq!(apply_operator(2, 7), 3);
    assert_eq!(apply_operator(4, 7), 5);
    assert_eq!(apply_operator(9, 7), 0);
    let mut out = Vec::new();
    append_index_sequence(4, 4, 10, &mut out);
    // i=2: (10, 11,12) 偶数順 / i=3: (11, 13,12) 奇数順
    assert_eq!(out, vec![10, 11, 12, 11, 13, 12]);
    let mut out2 = Vec::new();
    append_indices_u16(3, &[5, 6], 10, &mut out2);
    assert_eq!(out2, vec![15, 16]);
}

#[test]
fn barycentric_center() {
    // 重心点 (1/3,1/3,0): a=(0,0,0) b=(1,0,0) c=(0,1,0) への射影
    let (u, v, w) = barycentric(
        [1.0 / 3.0, 1.0 / 3.0, 0.0, 0.0],
        [0.0, 0.0, 0.0, 0.0],
        [1.0, 0.0, 0.0, 0.0],
        [0.0, 1.0, 0.0, 0.0],
    );
    assert!(approx(u + v + w, 1.0));
    assert!(approx(u, 1.0 / 3.0));
}

#[test]
fn gram_and_plane() {
    let tri = [[0.0, 0.0, 0.0, 0.0], [1.0, 0.0, 0.0, 0.0], [0.0, 1.0, 0.0, 0.0]];
    let g = triangle_inverse_gram(&tri);
    // e0=(-1,0,0) a=1, e1=(-1,1,0) b=2, c=e1・e0=1, det=1
    assert!(approx(g[0], 1.0));
    assert!(approx(g[1], 2.0));
    assert!(approx(g[2], 1.0));
    assert!(approx(g[3], 1.0)); // |e1 x e0| = |(0,0,1)| = 1
    let (n, off) = triangle_plane_from_points(tri[0], tri[1], tri[2]);
    assert!(approx(n[2], -1.0) || approx(n[2], 1.0));
    assert!(approx(off, 0.0));
}

#[test]
fn random_and_clip() {
    // seed=0: (0x3039 - 0) & 0x7fffffff = 12345
    assert!(approx(seeded_random_value(0, 1.0), 12345.0));
    let (code, lo, hi) = clip_plane_interval(
        [2.0, 0.0, 0.0, 0.0],
        [0.0; 4],
        [1.0, 0.0, 0.0, 0.0],
        0.0,
        5.0,
        0.0,
    );
    assert_eq!(code, 1);
    assert!(approx(lo, 0.0));
    assert!(approx(hi, 2.0));
    let (i0, i1, i2, ok) = index_source_fetch(&[10, 11, 12, 13], &[], 1, 0);
    assert!(ok && i0 == 10 && i1 == 11 && i2 == 12);
    let (_, _, _, ok2) = index_source_fetch(&[], &[], 1, 0);
    assert!(!ok2);
}

#[test]
fn texture_checks() {
    assert_eq!(check_texture_load(false, true, ".dds", 10, 0, 0), TextureLoadCheck::NoRenderer);
    assert_eq!(check_texture_load(true, true, ".png", 10, 0, 0), TextureLoadCheck::BadExtension);
    assert_eq!(check_texture_load(true, true, ".dds", 0, 0, 0), TextureLoadCheck::EmptyFile);
    assert_eq!(check_texture_load(true, true, ".dds", 10, 4, 0x10), TextureLoadCheck::BadFormat);
    assert_eq!(check_texture_load(true, true, ".dds", 10, 4, 0x3c), TextureLoadCheck::Ok);
}

