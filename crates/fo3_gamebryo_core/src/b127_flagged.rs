//! フラグ条件付き取得・設定の下書き。

/// 0x20 ビットがあれば 1、無ければ bit6 を返す。
pub fn va004d3380(flags: u32) -> u32 {
    let mut value = flags;
    if value & 0x20 != 0 {
        return 1;
    }
    value >>= 6;
    value & 1
}

/// フラグ bit0 が立っていれば 0、無ければ値を返す。
pub fn va004d3390(flags: u32, value: u32) -> u32 {
    if flags & 1 != 0 {
        0
    } else {
        value
    }
}

/// フラグ bit0 が無ければ 0、あれば値を返す。
pub fn va004d33a0(flags24: u32, value: i32) -> i32 {
    if flags24 & 1 == 0 {
        0
    } else {
        value
    }
}

/// フラグ bit0 が無く対象があればその値を、無ければ 0 を返す。
pub fn va004d3430(flags: u32, target_value: Option<u32>) -> u32 {
    if flags & 1 == 0 {
        if let Some(v) = target_value {
            return v;
        }
    }
    0
}

/// 対象があればその値へのポインタ、無ければ null を返す。
pub fn va004d3490(target: Option<&u32>) -> *const u32 {
    match target {
        Some(v) => v as *const u32,
        None => std::ptr::null(),
    }
}

/// 取得シームの結果が -1 なら 0 に読み替える。
pub fn va004d34c0(result: i32) -> i32 {
    if result == -1 {
        0
    } else {
        result
    }
}

/// フラグ bit0 がある時だけ部材取得シームの結果を返す。
pub fn va004d36a0(flags: u32, member: impl Fn() -> u32) -> u32 {
    let mut result = 0;
    if flags & 1 != 0 {
        result = member();
    }
    result
}

/// フラグ bit0 がある時は 0、無い時は部材計算シームへ委ねる。
pub fn va004d36d0(flags24: u32, a: i32, b: i32, part: impl Fn(i32, i32) -> i32) -> i32 {
    if flags24 & 1 != 0 {
        0
    } else {
        part(a, b)
    }
}

/// フラグ bit0 がある時だけ値を返す。
pub fn va004d37b0(flags: u32, value: u32) -> u32 {
    let mut result = 0;
    if flags & 1 != 0 {
        result = value;
    }
    result
}

/// フラグ bit0 が無い時だけデータポインタを返す。
pub fn va004d3780<T>(flags24: u32, data: *mut T) -> *mut T {
    let mut result = std::ptr::null_mut();
    if flags24 & 1 == 0 {
        result = data;
    }
    result
}

/// フラグ bit0 が無い時だけ値を書き込む。
pub fn va004d3790(flags24: u32, slot: &mut i32, value: i32) {
    if flags24 & 1 == 0 {
        *slot = value;
    }
}

/// フラグ bit0 がある時だけ値を書き込む。
pub fn va004d37c0(flags: u32, slot: &mut u32, input: u32) {
    if flags & 1 != 0 {
        *slot = input;
    }
}

/// フラグ bit0 と追加対象がある時だけ追加対象へ書き込む。
pub fn va004d37e0(flags: u32, extra: Option<&mut i32>, value: i32) {
    if flags & 1 != 0 {
        if let Some(e) = extra {
            *e = value;
        }
    }
}

/// 条件を満たす時だけペアを書き込む。
pub fn va004d3470(flags24: u32, target: Option<&mut [i32; 2]>, value: [i32; 2]) {
    if flags24 & 1 == 0 {
        if let Some(t) = target {
            *t = value;
        }
    }
}

/// 主参照があればその値、無ければ副参照シーム、どちらも無ければ 0。
pub fn va004c8f00(primary: Option<u32>, secondary: Option<u32>) -> u32 {
    if let Some(v) = primary {
        return v;
    }
    if let Some(v) = secondary {
        return v;
    }
    0
}

/// 主参照があればその内部値、無ければ副参照シーム、どちらも無ければ 0。
pub fn va004c8f20(primary: Option<i32>, secondary: Option<i32>) -> i32 {
    if let Some(v) = primary {
        return v;
    }
    if let Some(v) = secondary {
        return v;
    }
    0
}

/// レベル値を 12 ビット左シフトして float 化する（主→副→0）。
pub fn va004c8f80(primary: Option<i32>, secondary: Option<i32>) -> f32 {
    let v = if let Some(x) = primary {
        x
    } else if let Some(x) = secondary {
        x
    } else {
        0
    };
    (v << 12) as f32
}

/// レベル取得版（主→副→0、<<12 の float 化）。
pub fn va004c8f40(primary: Option<i32>, secondary: Option<i32>) -> f32 {
    let level = if let Some(x) = primary {
        x
    } else if let Some(x) = secondary {
        x
    } else {
        0
    };
    (level << 12) as f32
}

/// 期間が 0 でなければ、現在時刻シームと開始時刻の差が期間を超えるか。
pub fn va004c1f10(now: f32, start: f32, period: f32) -> bool {
    let mut result = false;
    if period != 0.0f32 {
        result = now - start > period;
    }
    result
}

/// 前任者が居て開始閾値シーム以下でなく、経過が期間を超えるか。
pub fn va004c46e0(has_prev: i32, t: f32, threshold: f32, now: f32, period: f32) -> bool {
    if has_prev == 0 {
        return false;
    }
    if threshold > t {
        return false;
    }
    now - t > period
}

/// 照明色をバイト分解して 0..1 へ変換する。
pub fn va004d4cf0(flags24: u32, lighting: Option<u32>, flags_dc: u32, source: Option<u32>) -> [f32; 3] {
    let color: u32 = if flags24 & 1 != 0 {
        if let Some(l) = lighting {
            if flags_dc & 1 != 0 {
                if let Some(s) = source {
                    s
                } else {
                    l
                }
            } else {
                l
            }
        } else {
            0
        }
    } else {
        0
    };
    [
        (color as u8) as f32 / 255.0,
        ((color as u16) >> 8) as u8 as f32 / 255.0,
        (color >> 16) as u8 as f32 / 255.0,
    ]
}

/// 参照チェーンを辿る取得（途中が無ければ 0）。
pub fn va004d93d0(link: Option<Option<Option<i32>>>) -> i32 {
    if let Some(middle) = link {
        if let Some(values) = middle {
            if let Some(v) = values {
                return v;
            }
        }
    }
    0
}

/// 参照チェーンを辿る取得（別所有者版、トレースは同一形）。
pub fn va004d93f0(link: Option<Option<Option<i32>>>) -> i32 {
    va004d93d0(link)
}

/// 参照チェーンを辿る取得（別所有者版、トレースは同一形）。
pub fn va004d9410(link: Option<Option<Option<i32>>>) -> i32 {
    va004d93d0(link)
}

/// ポインタがあればその先の値、無ければ 0。
pub fn va004d5230(ptr_value: Option<i32>) -> i32 {
    let mut result = 0;
    if let Some(v) = ptr_value {
        result = v;
    }
    result
}

/// 部材取得が 0 で、フラグが無く親があれば親の値を返す。
pub fn va004d5240(extra_value: i32, flags: u32, parent_value: Option<i32>) -> i32 {
    let mut result = extra_value;
    if result == 0 && flags & 1 == 0 {
        if let Some(p) = parent_value {
            result = p;
        }
    }
    result
}

/// 親フラグ述語: 自分側フラグ時は内部フラグ、無ければ親シームへ。
pub fn va004d4c50(flags24: u32, flags08: u32, parent: Option<impl Fn() -> bool>) -> bool {
    let mut result = true;
    if flags24 & 1 != 0 {
        if flags08 & 0x80000 == 0 {
            result = false;
        }
    } else if let Some(p) = parent {
        return p();
    } else {
        result = false;
    }
    result
}

/// フラグ bit2 で反転し bit1 で確定する述語。
pub fn va004d4c80(flags: u32, callee: Option<impl Fn() -> bool>) -> bool {
    let mut x = false;
    if flags & 4 != 0 {
        x = true;
    }
    if flags & 1 != 0 {
        x = !x;
    }
    if x {
        return true;
    }
    if flags & 1 != 0 {
        return false;
    }
    if let Some(c) = callee {
        return c();
    }
    false
}

/// グリッド座標があればハッシュシーム、無ければ識別子の下位 %10。
pub fn va004d4bb0(flags24: u32, coords: Option<(i32, i32)>, id: u32, hash: impl Fn(i32, i32) -> i32) -> i32 {
    if flags24 & 1 == 0 {
        let y = coords.map(|c| c.1).unwrap_or(0);
        let x = coords.map(|c| c.0).unwrap_or(0);
        return hash(x >> 5, y >> 5);
    }
    ((id & 0x00ff_ffff) % 10) as i32
}

/// 対象ポインタの2値をハッシュシームへ、フラグ時は識別子から桁を取る。
pub fn va004d4c00(flags24: u32, target: Option<(i32, i32)>, id: u32, hash: impl Fn(i32, i32) -> u32) -> u32 {
    if flags24 & 1 == 0 {
        let second = target.map(|t| t.1).unwrap_or(0);
        let first = target.map(|t| t.0).unwrap_or(0);
        return hash(first >> 3, second >> 3);
    }
    ((id & 0x00ff_ffff) % 100) / 10
}
