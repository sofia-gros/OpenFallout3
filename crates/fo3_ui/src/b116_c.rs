//! B116 下書き C: メニュー/マネージャ系の呼び出し列とグローバル参照 (台帳 G017 トレース準拠)

/// 00685b10 の対象
pub struct Stats {
    pub flag_21c: bool,
    pub sub: usize,
    pub tile: usize,
}

// 00685b10: flag を反転 (flag = (flag==false)) → result=query(sub) →
// tile へ (0xfaf, result を float 化, true) → refresh の順
pub fn toggle_stats(o: &mut Stats, query: impl Fn(usize) -> bool, mut set_tile: impl FnMut(usize, u32, f32, bool), mut refresh: impl FnMut()) {
    o.flag_21c = o.flag_21c == false;
    let result = query(o.sub);
    set_tile(o.tile, 0xfaf, result as u32 as f32, true);
    refresh();
}

// 00680580: マネージャがあれば part(0) → mgr(8) の順に呼ぶ
pub fn mgr_part_reset(present: bool, mut part: impl FnMut(i32), mut mgr: impl FnMut(i32)) {
    if present {
        part(0);
        mgr(8);
    }
}

// 006805b0: マネージャがあれば tile(0xfa3, 1.0, true) → part(0) → mgr(0x10) の順に呼ぶ
pub fn mgr_tile_part(present: bool, mut tile: impl FnMut(u32, f32, bool), mut part: impl FnMut(i32), mut mgr: impl FnMut(i32)) {
    if present {
        tile(0xfa3, 1.0, true);
        part(0);
        mgr(0x10);
    }
}

// 00680920: マネージャがあれば tile(0xfc4, text, true) → state(0x80, false) の順に呼ぶ
// (text は未特定の文字列グローバルのためハンドルとしてシーム引数で受ける)
pub fn mgr_tile_state(present: bool, text: usize, mut tile: impl FnMut(u32, usize, bool), mut state: impl FnMut(u32, bool)) {
    if present {
        tile(0xfc4, text, true);
        state(0x80, false);
    }
}

// 00684d90: 名前が無ければ "" として cmp(first の名前, second の名前) を返す
pub fn name_compare(first: Option<&str>, second: Option<&str>, cmp: impl Fn(&str, &str) -> i32) -> i32 {
    let a = first.unwrap_or("");
    let b = second.unwrap_or("");
    cmp(a, b)
}

// 00684e00: a=second の名前 (無ければ空文字列グローバル), b=first の名前とし、cmp(b, a) を返す
pub fn name_compare_rev(first: Option<&str>, second: Option<&str>, cmp: impl Fn(&str, &str) -> i32) -> i32 {
    let a = second.unwrap_or("");
    let b = first.unwrap_or("");
    cmp(b, a)
}

// 006859c0: 両者の名前文字列に対する大文字小文字を区別しない比較。
// 正典は比較関数の戻り値をそのまま返す: 折り畳み後のバイト列で最初に
// 異なる位置の差 (短い側が尽きた場合は終端 0 との差) を返す。
pub fn stricmp_names(a: &str, b: &str) -> i32 {
    let la = a.as_bytes();
    let lb = b.as_bytes();
    let n = la.len().max(lb.len());
    for i in 0..n {
        let ca = la.get(i).copied().unwrap_or(0).to_ascii_lowercase() as i32;
        let cb = lb.get(i).copied().unwrap_or(0).to_ascii_lowercase() as i32;
        if ca != cb {
            return ca - cb;
        }
    }
    0
}

/// 0068d9c0 の対象オブジェクト (0x108 フラグと 0x10C スタンプ)
pub struct Elapsed {
    pub flag108: u8,
    pub stamp: u32,
}

// 0068d9c0: 対象があり flag108!=0 かつ (now - stamp) が 0x1f4 超なら true
// (now はグローバル時刻ビットのため引数で受ける)
pub fn elapsed_flag(obj: Option<&Elapsed>, now: u32) -> bool {
    if let Some(o) = obj {
        if o.flag108 != 0 {
            let elapsed = now.wrapping_sub(o.stamp);
            if elapsed > 0x1f4 {
                return true;
            }
        }
    }
    false
}

/// 0068de70 の対象 (0x106 フラグ)
pub struct ModeO {
    pub flag106: u8,
}

// 0068de70: (global_a==0 || global_b!=0) の時だけ、mode が 2..=5 なら flag106=1
pub fn mode_set_flag(o: &mut ModeO, mode: i32, global_a: usize, global_b: usize) {
    if global_a == 0 || global_b != 0 {
        match mode {
            2 | 3 | 4 | 5 => {
                o.flag106 = 1;
            }
            _ => {}
        }
    }
}

// 00684920: arg[2]!=0 かつ get_value(0x36) > 0.0 の時だけ true
// (get_value はアクター値所有者の仮想呼び出しのためシーム)
pub fn actor_value_check(arg: &[i32], get_value: impl Fn(i32) -> f64) -> bool {
    let third = arg.get(2).copied().unwrap_or(0);
    third != 0 && get_value(0x36) > 0.0
}

/// 0069ba80 の対象
pub struct Stamp {
    pub prev: f32,
    pub stamp: f32,
    pub active: i32,
    pub start: f32,
    pub delta: f32,
    pub threshold: f32,
}

// 0069ba80: x-prev>gap なら prev=x, stamp=(rand()%1000)*scale。
// active なら vtable シーム (x) を呼び、非 active で x>threshold なら active=1, start=now, delta=0
pub fn stamp_update(o: &mut Stamp, x: f32, gap: f32, rand: impl Fn() -> i32, scale: f64, now: f32, mut vcall: impl FnMut(f32)) {
    if x - o.prev > gap {
        o.prev = x;
        // 正典: 倍率は double。double で乗算してから float へ丸める
        o.stamp = (((rand() % 1000) as f64) * scale) as f32;
    }
    if o.active != 0 {
        vcall(x);
    } else if x > o.threshold {
        o.active = 1;
        o.start = now;
        o.delta = 0.0;
    }
}

/// 0069b3f0 の対象
pub struct SceneO {
    pub scene: usize,
    pub mat_radius: Option<f32>,
}

// 0069b3f0: material があればその radius、無ければ既定 radius を使い、
// call(scene, radius * 3.0 * value) を呼ぶ。乗算は倍精度チェーンで
// 計算し、渡す直前に単精度へ丸める
pub fn scene_radius_call(o: &SceneO, value: f32, default_radius: f32, mut call: impl FnMut(usize, f32)) {
    let radius = o.mat_radius.unwrap_or(default_radius);
    call(o.scene, ((radius as f64) * 3.0 * (value as f64)) as f32);
}

// 00689060: マネージャがあり (Some(disabled)) かつ disabled でない時だけ、
// (x/extent_x, y/extent_y) を double 経由で float 化して呼ぶ。extent はグローバルのため引数
pub fn normalized_input(manager_disabled: Option<bool>, x: i32, y: i32, extent_x: i32, extent_y: i32, mut call: impl FnMut(f32, f32)) {
    if let Some(disabled) = manager_disabled {
        if !disabled {
            let nx = (x as f64 / extent_x as f64) as f32;
            let ny = (y as f64 / extent_y as f64) as f32;
            call(nx, ny);
        }
    }
}

/// 0069a6a0 のウィジェット
pub struct W {
    pub low: u8,
    pub flags: u8,
}

// 0069a6a0: 3 ウィジェット (ID 0x3e9, 0x3f8, 0x423 の順に取得される想定) を先に全部読み、
// first/second/third = 存在すれば ((~low) & 1) != 0、無ければ false と決めてから、
// true のものへ順に flags |= 1 する
pub fn widget_flags(widgets: &mut [Option<W>; 3]) {
    let mut vals = [false; 3];
    for i in 0..3 {
        vals[i] = match &widgets[i] {
            Some(w) => (!w.low & 1) != 0,
            None => false,
        };
    }
    for i in 0..3 {
        if vals[i] {
            if let Some(w) = &mut widgets[i] {
                w.flags |= 1;
            }
        }
    }
}

#[cfg(test)]
mod tests_vv91 {
    use super::*;

    #[test]
    fn stricmp_returns_byte_difference() {
        assert_eq!(stricmp_names("c", "a"), 2);
        assert_eq!(stricmp_names("a", "c"), -2);
        assert_eq!(stricmp_names("ab", "a"), 'b' as i32);
        assert_eq!(stricmp_names("ABC", "abc"), 0);
    }
}
