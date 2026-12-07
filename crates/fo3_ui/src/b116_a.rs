//! B116 下書き A: 純粋計算・フィールド代入・単純シーム (台帳 G017 トレース準拠)

// 00689190: 値の段階判定 (100/75/50/25 の順に評価)
pub fn tier_from_value(value: i32) -> i32 {
    if value >= 100 {
        return 0;
    }
    if value >= 75 {
        return 1;
    }
    if value >= 50 {
        return 2;
    }
    if value >= 25 {
        return 3;
    }
    4
}

// 006841f0: 値からコードへの switch
pub fn code_for_value(value: i32) -> i32 {
    match value {
        0 => 25,
        1 => 28,
        2 => 26,
        3 => 27,
        4 => 30,
        5 => 29,
        _ => -1,
    }
}

// 006848a0: 0..=4 なら out へ同値を書いて true、それ以外は false
pub fn identity_index_out(a: u32, out: &mut i32) -> bool {
    match a {
        0..=4 => {
            *out = a as i32;
            true
        }
        _ => false,
    }
}

// 0068d640: on なら flags |= mask、off なら flags &= !mask
pub fn set_mask_flag(flags: &mut u32, mask: u32, on: bool) {
    if on {
        *flags |= mask;
    } else {
        *flags &= !mask;
    }
}

/// 0068d900 の対象オブジェクト (オフセット 0xF0 のバイトフィールド)
pub struct FlagF0 {
    pub field_f0: u8,
}

// 0068d900: グローバル対象が存在する時だけ field_f0 へ書く
pub fn set_global_flag_f0(obj: Option<&mut FlagF0>, flag: u8) {
    if let Some(o) = obj {
        o.field_f0 = flag;
    }
}

// 006875a0: メニューが存在する時だけ、その更新メソッドへ option を渡す (シーム)
pub fn update_menu_option(menu: Option<&mut dyn FnMut(u32)>, option: u8) {
    if let Some(m) = menu {
        m(option as u32);
    }
}

/// 0068d620 のテーブル要素
pub struct EntryV {
    pub value: usize,
}

// 0068d620: テーブル[index] が存在すればその value、無ければ None (原典は 0 を返す)
pub fn indexed_entry_value(table: &[Option<EntryV>], index: usize) -> Option<usize> {
    match table.get(index) {
        Some(Some(e)) => Some(e.value),
        _ => None,
    }
}

/// タイル値取得シームを持つ汎用タイル
pub struct TileF;

/// 006847a0 のメニュー (タイルを保持)
pub struct MenuP {
    pub tile: TileF,
}

// 006847a0: メニューがあれば tile の 0x1004 を unsigned 化し char で返す、無ければ 0
pub fn menu_page_char(menu: Option<&MenuP>, get: impl Fn(&TileF, u32) -> f32) -> i8 {
    let page: u32 = match menu {
        Some(m) => get(&m.tile, 0x1004) as u32,
        None => 0,
    };
    page as u8 as i8
}

/// 0069e120 の対象
pub struct ActivateO {
    pub active: bool,
    pub value: f32,
    pub elapsed: f32,
}

// 0069e120: 未 active の時だけ value=-1.0, active=true, elapsed=0.0 の順に代入
pub fn activate_once(o: &mut ActivateO) {
    if !o.active {
        o.value = -1.0;
        o.active = true;
        o.elapsed = 0.0;
    }
}

// 00684310: tile の 0x1004 を unsigned 化して返す
pub fn tile_value_u32_a(tile: &TileF, get: impl Fn(&TileF, u32) -> f32) -> u32 {
    get(tile, 0x1004) as u32
}

// 00684350: 別オブジェクト版。同じく tile の 0x1004 を unsigned 化して返す
pub fn tile_value_u32_b(tile: &TileF, get: impl Fn(&TileF, u32) -> f32) -> u32 {
    get(tile, 0x1004) as u32
}

/// 006853e0 の検索結果要素
pub struct EntryKv {
    pub value: i32,
}

// 006853e0: 検索シームが要素を返せばその value、無ければ 0
pub fn lookup_entry_value(find: impl Fn(i32, i32) -> Option<EntryKv>, a: i32, b: i32) -> i32 {
    match find(a, b) {
        Some(e) => e.value,
        None => 0,
    }
}

// 0068d5f0: *index=1 から 29 まで走査し、空きがあればその場で false。全て埋まれば true
pub fn all_slots_filled(entries: &[usize], index: &mut i32) -> bool {
    *index = 1;
    while *index <= 29 {
        if entries[*index as usize] == 0 {
            return false;
        }
        *index += 1;
    }
    true
}

// 006841c0: component*8 シフトでバイト成分を取り出す
pub fn byte_component(values: &[u32], index: usize, component: u32) -> u32 {
    let shift = component * 8;
    (values[index] & (255u32 << shift)) >> shift
}

// 0068d550: 二乗和に対するビット操作式の近似平方根逆数。
// 変換テーブルは未特定の定数のためシーム (引数) として分離する。
pub fn fast_rsqrt_approx(v: &[f32], table: &[u32]) -> f32 {
    let mut f = v[0] * v[0] + v[1] * v[1] + v[2] * v[2];
    let mut p = f.to_bits();
    if p == 0 {
        return 0.0;
    }
    let mut e: i16 = ((p >> 23) - 0x7f) as i16;
    p &= 0x7fffff;
    if e & 1 != 0 {
        p |= 0x800000;
    }
    e >>= 1;
    p = table[(p >> 16) as usize] | (((e + 0x7f) as u32) << 23);
    f = f32::from_bits(p);
    f
}

// 006890f0: 多角形内外判定 (PNPoly 型のトレースをそのまま写す)
pub fn point_in_polygon(pgon: &[[f64; 2]], point: [f64; 2]) -> i32 {
    let numverts = pgon.len() as i32;
    let tx = point[0];
    let ty = point[1];
    let mut vtx0 = pgon[(numverts - 1) as usize];
    let mut yflag0: i32 = (vtx0[1] >= ty) as i32;
    let mut inside_flag: i32 = 0;
    let mut idx: usize = 0;
    let mut j = numverts + 1;
    loop {
        j -= 1;
        if j == 0 {
            break;
        }
        let vtx1 = pgon[idx];
        let yflag1: i32 = (vtx1[1] >= ty) as i32;
        if yflag0 != yflag1 {
            if (((vtx1[1] - ty) * (vtx0[0] - vtx1[0]) >= (vtx1[0] - tx) * (vtx0[1] - vtx1[1])) as i32) == yflag1 {
                inside_flag = if inside_flag == 0 { 1 } else { 0 };
            }
        }
        yflag0 = yflag1;
        vtx0 = vtx1;
        idx += 1;
    }
    inside_flag
}

/// 006996a0 の対象
pub struct Timed {
    pub active: bool,
    pub start: f32,
    pub amount: f32,
    pub duration: f32,
    pub elapsed: f32,
}

// 006996a0: active=true, amount=value, duration=ms*0.0010000000474974513, start=now, elapsed=0
pub fn start_timed(o: &mut Timed, value: f32, milliseconds: f32, now: f32) {
    o.active = true;
    o.amount = value;
    o.duration = (milliseconds as f64 * 0.0010000000474974513) as f32;
    o.start = now;
    o.elapsed = 0.0;
}

/// 006996e0 の対象
pub struct FadeA {
    pub active: bool,
    pub start: f32,
    pub m7c: f32,
    pub m80: f32,
    pub m84: f32,
    pub m88: f32,
}

// 006996e0: active=true, m7c=a, m80=b, m84=c, start=now, m88=0
pub fn fade_start_a(o: &mut FadeA, a: f32, b: f32, c: f32, now: f32) {
    o.active = true;
    o.m7c = a;
    o.m80 = b;
    o.m84 = c;
    o.start = now;
    o.m88 = 0.0;
}

/// 00696f90 の対象
pub struct FadeB {
    pub active: bool,
    pub start: f32,
    pub m30: f32,
    pub m34: f32,
    pub m38: f32,
    pub m3c: f32,
    pub m40: f32,
    pub m48: f32,
}

// 00696f90: active=true, m34=m30=a, m38=b, m40=c, start=now, m3c=m48=0
pub fn fade_start_b(o: &mut FadeB, a: f32, b: f32, c: f32, now: f32) {
    o.active = true;
    o.m34 = a;
    o.m30 = a;
    o.m38 = b;
    o.m40 = c;
    o.start = now;
    o.m3c = 0.0;
    o.m48 = 0.0;
}

/// 0069e0b0 の対象
pub struct FadeC {
    pub active: bool,
    pub start: f32,
    pub m2a0: f32,
    pub m2a4: f32,
    pub m2a8: f32,
}

// 0069e0b0: active=true, m2a0=a, m2a4=m2a8=b, start=now (第3引数は代入に使われない)
pub fn fade_start_c(o: &mut FadeC, a: f32, b: f32, _c: f32, now: f32) {
    o.active = true;
    o.m2a0 = a;
    o.m2a4 = b;
    o.m2a8 = b;
    o.start = now;
}

/// 00696fd0 の対象 (ペアは (first, second))
pub struct Snap {
    pub active: bool,
    pub start: f32,
    pub first: (u32, u32),
    pub second: (u32, u32),
    pub third: (u32, u32),
    pub saved: (u32, u32),
}

// 00696fd0: active=true, 3 ペアをコピー, start=now, saved=グローバルペア (シーム引数)
pub fn snapshot_start(o: &mut Snap, a: (u32, u32), b: (u32, u32), c: (u32, u32), global_pair: (u32, u32), now: f32) {
    o.active = true;
    o.first = a;
    o.second = b;
    o.third = c;
    o.start = now;
    o.saved = global_pair;
}

