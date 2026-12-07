//! `populate_grass_instances` のテスト（親モジュールから分割）。

use super::super::b022_grass::{GrassCache, GrassGroup};
use super::*;
use std::cell::Cell;

/// テスト用のグループを作る。
fn group(first: u16, second: u16, cell: [i32; 2], remaining: u16) -> GrassGroup {
    GrassGroup {
        first_value: first,
        second_value: second,
        cell,
        remaining,
        settings: [0; 0x20],
        node_object: 555,
        instances: Vec::new(),
        bounds_updates: 0,
    }
}

/// テスト用のパラメータを作る。
fn param(spread: f32, third: f32) -> GrassParamBlock {
    GrassParamBlock {
        word_at_04: 42,
        raw: [3; 0x20],
        spread_factor: spread,
        third_value: third,
    }
}

#[test]
fn populate_lookup_failure_returns_without_side_effects() {
    // キャッシュとグループが既にあっても、ジオメトリが引けなけ
    // れば即座に戻り、範囲更新も後段処理も行わない。
    let mut holder = ArrayHolder::default();
    holder.create(
        42,
        GrassCache {
            cached_geometry: 99,
            raw: [0; 0x20],
            groups: vec![group(1, 2, [3, 4], 5)],
        },
    );
    let param = param(0.0, 0.0);
    let mut created = 0u32;
    let lookup = |_: &GrassParamBlock| -> Option<usize> { None };
    let create = |_: usize, _: i32, _: i32, _: i32| -> GrassGroup { unreachable!() };
    let node_called = Cell::new(false);
    let vb_called = Cell::new(false);
    let mut total = 0u32;
    {
        let mut seams = GrassGroupSeams {
            lookup_geometry: &lookup,
            create_group: &create,
            attach: &mut |_| {},
            created_counter: &mut created,
        };
        let mut seed_fn = |_: u32| {};
        let mut next_fn = || -> u32 { 0 };
        let mut random = GrassRandom {
            seed: &mut seed_fn,
            next: &mut next_fn,
        };
        populate_grass_instances(
            &mut holder,
            &mut total,
            7,
            3,
            4,
            &param,
            &[[0.0; 3]; 4],
            &[0.5; 4],
            4,
            &mut seams,
            &mut random,
            |_| 0,
            || node_called.set(true),
            |_, _| vb_called.set(true),
        );
    }
    // 全体カウンタへの加算だけが先に行われ、それ以外は無変化。
    assert_eq!(total, 4);
    let g = &holder.caches[0].groups[0];
    assert_eq!(g.bounds_updates, 0);
    assert!(g.instances.is_empty());
    assert!(!node_called.get());
    assert!(!vb_called.get());
}

#[test]
fn populate_uses_group_produced_by_get_or_create() {
    // 残量 0 の一致グループ A と残量ありの一致グループ B がある
    // 場合、取得・生成は A を捨てて新規グループを作る。配置は
    // その新規グループへ行われ、B には触れない。
    let mut holder = ArrayHolder::default();
    holder.create(
        42,
        GrassCache {
            cached_geometry: 99,
            raw: [0; 0x20],
            groups: vec![group(1, 2, [3, 4], 0), group(1, 3, [3, 4], 7)],
        },
    );
    let param = param(0.0, 0.0);
    let mut created = 0u32;
    let lookup = |_: &GrassParamBlock| -> Option<usize> { Some(99) };
    let create = |_: usize, x: i32, y: i32, _: i32| group(1, 2, [x, y], 3);
    let mut total = 0u32;
    {
        let mut seams = GrassGroupSeams {
            lookup_geometry: &lookup,
            create_group: &create,
            attach: &mut |_| {},
            created_counter: &mut created,
        };
        let mut seed_fn = |_: u32| {};
        let mut next_fn = || -> u32 { 0 };
        let mut random = GrassRandom {
            seed: &mut seed_fn,
            next: &mut next_fn,
        };
        populate_grass_instances(
            &mut holder,
            &mut total,
            7,
            3,
            4,
            &param,
            &[[1.0, 2.0, 3.0]; 2],
            &[0.5; 2],
            2,
            &mut seams,
            &mut random,
            |_| 0,
            || {},
            |_, _| {},
        );
    }
    assert_eq!(created, 1);
    let groups = &holder.caches[0].groups;
    assert_eq!(groups.len(), 2);
    // 先に残っていた B は無変化。
    assert!(groups[0].instances.is_empty());
    assert_eq!(groups[0].bounds_updates, 0);
    // 新規グループへ 2 件入り、範囲更新は 1 回。
    assert_eq!(groups[1].instances.len(), 2);
    assert_eq!(groups[1].bounds_updates, 1);
}

#[test]
fn populate_normal_fill_and_tail_calls() {
    let mut holder = ArrayHolder::default();
    let param = param(0.0, 0.0);
    let mut created = 0u32;
    let lookup = |_: &GrassParamBlock| -> Option<usize> { Some(99) };
    let create = |_: usize, x: i32, y: i32, _: i32| group(1, 2, [x, y], 10);
    let node_called = Cell::new(false);
    let vb_args = Cell::new(None);
    let mut total = 0u32;
    {
        let mut seams = GrassGroupSeams {
            lookup_geometry: &lookup,
            create_group: &create,
            attach: &mut |_| {},
            created_counter: &mut created,
        };
        let mut seed_fn = |_: u32| {};
        let mut next_fn = || -> u32 { 0 };
        let mut random = GrassRandom {
            seed: &mut seed_fn,
            next: &mut next_fn,
        };
        populate_grass_instances(
            &mut holder,
            &mut total,
            7,
            3,
            4,
            &param,
            &[[1.0, 2.0, 3.0]; 3],
            &[0.5; 3],
            3,
            &mut seams,
            &mut random,
            |_| 0,
            || node_called.set(true),
            |a, b| vb_args.set(Some((a, b))),
        );
    }
    assert_eq!(total, 3);
    let g = &holder.caches[0].groups[0];
    assert_eq!(g.instances.len(), 3);
    for (inst, k) in &g.instances {
        assert_eq!(*inst, [1.0, 2.0, 3.0, 0.5]);
        assert_eq!(*k, 7);
    }
    assert_eq!(g.bounds_updates, 1);
    assert!(node_called.get());
    assert_eq!(vb_args.get(), Some((7, 7)));
}

#[test]
fn populate_clamps_scale() {
    // ばらつき 0・第 3 値 0 のとき第 4 成分は入力スケールそのも
    // のになり、1 以上は 0.99、負は 0 へクランプされる。
    let mut holder = ArrayHolder::default();
    let param = param(0.0, 0.0);
    let mut created = 0u32;
    let lookup = |_: &GrassParamBlock| -> Option<usize> { Some(99) };
    let create = |_: usize, x: i32, y: i32, _: i32| group(1, 2, [x, y], 10);
    let mut total = 0u32;
    {
        let mut seams = GrassGroupSeams {
            lookup_geometry: &lookup,
            create_group: &create,
            attach: &mut |_| {},
            created_counter: &mut created,
        };
        let mut seed_fn = |_: u32| {};
        let mut next_fn = || -> u32 { 0 };
        let mut random = GrassRandom {
            seed: &mut seed_fn,
            next: &mut next_fn,
        };
        populate_grass_instances(
            &mut holder,
            &mut total,
            7,
            3,
            4,
            &param,
            &[[0.0; 3]; 2],
            &[2.0, -1.0],
            2,
            &mut seams,
            &mut random,
            |_| 0,
            || {},
            |_, _| {},
        );
    }
    let g = &holder.caches[0].groups[0];
    assert_eq!(g.instances[0].0[3], 0.99);
    assert_eq!(g.instances[1].0[3], 0.0);
}

#[test]
fn populate_computes_in_double_and_rounds_once() {
    // 乱数 22222・ばらつき 0.3・スケール 1.2 の組では、倍精度で
    // 評価して 1 回丸めた値と、単精度のまま計算した値が異なる。
    let mut holder = ArrayHolder::default();
    let param = param(0.3, 0.0);
    let mut created = 0u32;
    let lookup = |_: &GrassParamBlock| -> Option<usize> { Some(99) };
    let create = |_: usize, x: i32, y: i32, _: i32| group(1, 2, [x, y], 10);
    let mut total = 0u32;
    {
        let mut seams = GrassGroupSeams {
            lookup_geometry: &lookup,
            create_group: &create,
            attach: &mut |_| {},
            created_counter: &mut created,
        };
        let mut seed_fn = |_: u32| {};
        let mut seq = vec![22222u32, 0].into_iter();
        let mut next_fn = move || seq.next().unwrap_or(0);
        let mut random = GrassRandom {
            seed: &mut seed_fn,
            next: &mut next_fn,
        };
        populate_grass_instances(
            &mut holder,
            &mut total,
            7,
            3,
            4,
            &param,
            &[[0.0; 3]; 1],
            &[1.2],
            1,
            &mut seams,
            &mut random,
            |_| 0,
            || {},
            |_, _| {},
        );
    }
    let got = holder.caches[0].groups[0].instances[0].0[3];
    let rand1 = (22222f64 / 65534.0 - 1.0) as f32;
    let expected = ((1.0 - 0.3f32 as f64 + 0.3f32 as f64 * 0.5 * rand1 as f64)
        * 1.2f32 as f64) as f32;
    let rand1_f32 = 22222f32 / 65534.0 - 1.0;
    let naive_f32 = (1.0f32 - 0.3 + 0.3 * 0.5 * rand1_f32) * 1.2f32;
    assert_ne!(naive_f32, expected);
    assert_eq!(got, expected);
}

#[test]
fn populate_reads_third_value_as_float() {
    // 第 3 値 1.5（浮動小数）× 第 2 乱数 1.0 × 100 の床 = 150 が、
    // クランプ後のスケール 0.5 へ加わる（クランプが先、床の加
    // 算が後なので最終値は 1 を超える）。
    let mut holder = ArrayHolder::default();
    let param = param(0.0, 1.5);
    let mut created = 0u32;
    let lookup = |_: &GrassParamBlock| -> Option<usize> { Some(99) };
    let create = |_: usize, x: i32, y: i32, _: i32| group(1, 2, [x, y], 10);
    let mut total = 0u32;
    {
        let mut seams = GrassGroupSeams {
            lookup_geometry: &lookup,
            create_group: &create,
            attach: &mut |_| {},
            created_counter: &mut created,
        };
        let mut seed_fn = |_: u32| {};
        let mut seq = vec![0u32, 32767].into_iter();
        let mut next_fn = move || seq.next().unwrap_or(0);
        let mut random = GrassRandom {
            seed: &mut seed_fn,
            next: &mut next_fn,
        };
        populate_grass_instances(
            &mut holder,
            &mut total,
            7,
            3,
            4,
            &param,
            &[[0.0; 3]; 1],
            &[0.5],
            1,
            &mut seams,
            &mut random,
            |_| 0,
            || {},
            |_, _| {},
        );
    }
    let got = holder.caches[0].groups[0].instances[0].0[3];
    assert_eq!(got, 150.5);
}
