//! 最も大きな 3 関数の要素の下書き (台帳 G025 行 237, 271, 334)。
//! 本体は未モデル化の構築・統合処理に依存するため、トレースから
//! 切り出せる判定と算術を写し、残りはシーム境界とする (部分着地)。

/// VA 00914b20: 方向ベクトルを組み立てて要素へ登録を試みる。
/// dir.x = 定数シーム値、rest = (float)(0.0 / 除数シーム値)。
/// index >= size の場合: dir.z = rest、dir.y = dir.z、
/// size = index + 1 とし、elem の判定シームが真なら count++。
/// そうでない場合: dir.z = rest、dir.y = dir.z とし
/// ok = elem の判定、dir.x = 定数、dir.z = rest、dir.y = dir.z
/// と組み立て直して、ok なら base[index] の別判定シームが真の
/// とき count++、ok でなければ base[index] の判定シームが真の
/// とき count-- し、最後に base[index] = elem を格納する。
/// 戻り値は (size, count)。
pub fn va_00914b20_insert(
    size: &mut u32,
    count: &mut i32,
    index: u32,
    dir_x_const: f32,
    divisor: f64,
    elem_test: impl Fn([f32; 3]) -> bool,
    base_test: impl Fn(usize, [f32; 3]) -> bool,
    base_test2: impl Fn(usize, [f32; 3]) -> bool,
    store: impl Fn(usize),
) {
    let mut dir = [0.0f32; 3];
    dir[0] = dir_x_const;
    let rest = (0.0f64 / divisor) as f32;
    if index >= *size {
        dir[2] = rest;
        dir[1] = dir[2];
        *size = index + 1;
        if elem_test(dir) {
            *count += 1;
        }
    } else {
        dir[2] = rest;
        dir[1] = dir[2];
        let ok = elem_test(dir);
        dir[0] = dir_x_const;
        dir[2] = rest;
        dir[1] = dir[2];
        if ok {
            if base_test2(index as usize, dir) {
                *count += 1;
            }
        } else {
            if base_test(index as usize, dir) {
                *count -= 1;
            }
        }
        store(index as usize);
    }
}

/// setEmptyBounds 要素 (VA 00919380 のインライン相当):
/// max = 全成分 -FLT_MAX 相当、min = 全成分 +FLT_MAX 相当。
pub fn va_00919380_empty_bounds() -> ([f32; 4], [f32; 4]) {
    ([-3.40282e38; 4], [3.40282e38; 4])
}

/// VA 00919380 の境界統合要素: 有効なセクションごとに
/// レンダラシームで箱を取り、max へ setMax4、min へ setMin4
/// する (hk_lazy_create の要素を使用)。
pub fn va_00919380_merge_bounds(
    sections: &[(bool, [f32; 4], [f32; 4])],
    maxv: &mut [f32; 4],
    minv: &mut [f32; 4],
) {
    for &(enabled, bmin, bmax) in sections.iter() {
        if enabled {
            *maxv = crate::hk_lazy_create::set_max4(*maxv, bmax);
            *minv = crate::hk_lazy_create::set_min4(*minv, bmin);
        }
    }
}

/// VA 00919380 の再利用判定要素: storage を走査し、source が一致し
/// かつ left の要素数が item の collection 件数と等しい item が
/// あれば再利用する (retained へ追加する側はシーム)。
pub fn va_00919380_find_reuse(
    storage: &[(u64, i32)],
    source: u64,
    left_size: i32,
) -> Option<usize> {
    for (i, &(src, coll_count)) in storage.iter().enumerate() {
        if source == src && left_size == coll_count {
            return Some(i);
        }
    }
    None
}

/// VA 0091fe80 の前段要素: refresh フラグがあれば manifold
/// リフレッシュシーム (0091fdb0) を呼び、拘束列の確保数を
/// manifold 数 + userPlanes + 10、実サイズを manifold 数として
/// 構築し、容量 - サイズ < userPlanes なら
/// サイズ + userPlanes まで予約する。
/// 戻り値は (確保数, 実サイズ, 予約後の容量)。
pub fn va_0091fe80_prepare(
    refresh_flag: bool,
    manifold_size: i32,
    user_planes: i32,
    refresh: impl Fn(),
    reserve: impl Fn(i32),
) -> (i32, i32, i32) {
    if refresh_flag {
        refresh();
    }
    let alloc = manifold_size + user_planes + 10;
    let size = manifold_size;
    let mut cap = alloc;
    if cap - size < user_planes {
        reserve(size + user_planes);
        cap = size + user_planes;
    }
    (alloc, size, cap)
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    #[test]
    fn insert_00914b20() {
        // 拡張側: index >= size。
        let mut size = 2u32;
        let mut count = 0i32;
        va_00914b20_insert(
            &mut size,
            &mut count,
            5,
            1.0,
            2.0,
            |d| {
                assert_eq!(d, [1.0, 0.0, 0.0]);
                true
            },
            |_, _| false,
            |_, _| false,
            |_| {},
        );
        assert_eq!(size, 6);
        assert_eq!(count, 1);
        // 既存側: ok で base_test2 が真なら count++、store が呼ばれる。
        let stored = RefCell::new(Vec::new());
        let mut size2 = 10u32;
        let mut count2 = 0i32;
        va_00914b20_insert(
            &mut size2,
            &mut count2,
            3,
            1.0,
            2.0,
            |_| true,
            |_, _| false,
            |_, _| true,
            |i| stored.borrow_mut().push(i),
        );
        assert_eq!(count2, 1);
        assert_eq!(*stored.borrow(), vec![3]);
        // 既存側: ok でなく base_test が真なら count--。
        let mut count3 = 5i32;
        let mut size3 = 10u32;
        va_00914b20_insert(&mut size3, &mut count3, 3, 1.0, 2.0, |_| false, |_, _| true, |_, _| false, |_| {});
        assert_eq!(count3, 4);
    }

    #[test]
    fn bounds_00919380() {
        let (maxv, minv) = va_00919380_empty_bounds();
        assert_eq!(maxv, [-3.40282e38; 4]);
        assert_eq!(minv, [3.40282e38; 4]);
        let mut mx = maxv;
        let mut mn = minv;
        va_00919380_merge_bounds(
            &[(true, [0.0, 0.0, 0.0, 0.0], [1.0, 2.0, 3.0, 4.0]), (false, [9.0; 4], [9.0; 4])],
            &mut mx,
            &mut mn,
        );
        assert_eq!(mx, [1.0, 2.0, 3.0, 4.0]);
        assert_eq!(mn, [0.0, 0.0, 0.0, 0.0]);
        assert_eq!(va_00919380_find_reuse(&[(10, 3), (20, 5)], 20, 5), Some(1));
        assert_eq!(va_00919380_find_reuse(&[(10, 3)], 20, 5), None);
        assert_eq!(va_00919380_find_reuse(&[(20, 4)], 20, 5), None);
    }

    #[test]
    fn prepare_0091fe80() {
        let log = RefCell::new(Vec::new());
        let (alloc, size, cap) = va_0091fe80_prepare(true, 3, 2, || log.borrow_mut().push("r"), |_| {
            log.borrow_mut().push("res")
        });
        assert_eq!((alloc, size), (15, 3));
        // cap - size = userPlanes + 10 >= userPlanes なので予約なし
        // (トレースの判定はこの構成では常に不発だが、形として残す)。
        assert_eq!(cap, 15);
        assert_eq!(*log.borrow(), vec!["r"]);
    }
}
