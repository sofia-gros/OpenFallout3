//! B112 行グループ B（台帳 G019、アドレス 0x0074axxx–0x0074dxxx 帯）。
//! トレースの文順どおり。未モデル化 callee はクロージャ／Events シーム。

use crate::b112_seams::Events;

// ---- G019:166 — actor 状態が 4 か 9 なら Cancel して 0、
// そうでなければ移動シームの結果（定数シーム値は引数）。
pub fn row166_cancel_or_move(
    actor_state: i32,
    events: &mut Events,
    move_seam: &mut dyn FnMut() -> u8,
) -> u8 {
    if actor_state == 4 || actor_state == 9 {
        events.record0("actor.Cancel");
        return 0;
    }
    move_seam()
}

// ---- G019:256 — form が無いか index が 0x7f なら 0。データ引きの後、
// entries[index].value0e を返す。データが無ければ 0。
pub struct Entry256 {
    pub value0e: i32,
}
pub fn row256_entry_value(
    form_id: Option<u32>,
    index: usize,
    lookup: &mut dyn FnMut(u32) -> Option<Vec<Entry256>>,
) -> i32 {
    if form_id.is_none() || index == 0x7f {
        return 0;
    }
    let data = match lookup(form_id.unwrap()) {
        None => return 0,
        Some(d) => d,
    };
    data[index].value0e
}

// ---- G019:237 — 参照カウント付きポインタの代入:
// 旧値が rhs と違い、旧値があれば解放シーム、新値があれば増分シーム。
pub struct RefPointer {
    pub value: Option<usize>,
}
pub fn row237_assign(
    ptr: &mut RefPointer,
    rhs: Option<usize>,
    release: &mut dyn FnMut(usize),
    incref: &mut dyn FnMut(usize),
) {
    if ptr.value != rhs {
        if let Some(old) = ptr.value {
            release(old);
        }
        ptr.value = rhs;
        if let Some(new) = ptr.value {
            incref(new);
        }
    }
}

// ---- G019:276 — フィールドが object と違えば: 旧値の減分、新値代入、新値の増分。
pub struct RefField {
    pub field: Option<usize>,
}
pub fn row276_assign_ref(
    obj: &mut RefField,
    object: Option<usize>,
    decref: &mut dyn FnMut(usize),
    incref: &mut dyn FnMut(usize),
) {
    if obj.field != object {
        if let Some(old) = obj.field {
            decref(old);
        }
        obj.field = object;
        if let Some(new) = obj.field {
            incref(new);
        }
    }
}

// ---- G019:269 — active の間、リストを辿って payload の値の OR を蓄積し、
// mask との AND が 0 より大きいかを返す。終端条件は next==0 かつ payload==0。
pub struct Entry269 {
    pub payload_value: Option<i32>,
    pub is_last: bool,
}
pub fn row269_accumulate(entries: &[Entry269], active: bool, mask: i32) -> (i32, bool) {
    let mut accumulated = 0i32;
    if active {
        accumulated = 0;
        for e in entries {
            if e.is_last && e.payload_value.is_none() {
                break;
            }
            if let Some(v) = e.payload_value {
                accumulated |= v;
            }
        }
    }
    let combined = accumulated & mask;
    (accumulated, combined > 0)
}

// ---- G019:277 — スロットごとの 2bit キャッシュ:
// shift = slot*2-6、shift>0x20 なら true。bit0 があれば true、bit1 があれば
// false、どちらも無ければ計算シームの結果をキャッシュして返す。
pub struct BitCache {
    pub cache: u32,
}
pub fn row277_cached_query(
    obj: &mut BitCache,
    data: Option<&mut dyn FnMut(i32) -> bool>,
    data_blocked: bool,
    slot: i32,
) -> bool {
    if data.is_none() || data_blocked {
        return true;
    }
    let shift = slot * 2 - 6;
    if shift > 0x20 {
        return true;
    }
    let bits = obj.cache >> shift;
    if bits & 1 != 0 {
        return true;
    }
    if bits & 2 != 0 {
        return false;
    }
    let compute = data.unwrap();
    let result = compute(slot);
    obj.cache |= (if result { 1 } else { 2 }) << shift;
    result
}

// ---- G019:152 — 点の各成分へ scale=0.1428767293691635 を掛けて body シームへ。
pub struct Point3 {
    pub x: f64,
    pub y: f64,
    pub z: f64,
}
pub fn row152_set_body_scale(
    body_present: bool,
    value: &Point3,
    body_set: &mut dyn FnMut(f32, f32, f32),
) {
    if body_present {
        let scale = 0.1428767293691635f64;
        let sx = (value.x * scale) as f32;
        let sy = (value.y * scale) as f32;
        let sz = (value.z * scale) as f32;
        body_set(sx, sy, sz);
    }
}

// ---- G019:208 — 手続きサイズ計算:
// p があり r のスロットが偽なら n=0xc（p.flags&0x800 で 0x18）、n+=0x2c、
// r の別スロットが真なら n+=0xc、偽なら n+=8 し、
// その偽の場合だけ version>=0x77 で n+=8。
pub fn row208_procedure_size(
    p: Option<u32>,           // p の flags（存在しない場合は None）
    r_slot22c_false: bool,    // p 存在かつ r->v22c(0) が偽
    r_slot100: bool,          // r->v100()
    version: i32,
) -> u16 {
    let mut n: u16 = 0;
    if let Some(flags) = p {
        if r_slot22c_false {
            n = 0xc;
            if flags & 0x800 != 0 {
                n = 0x18;
            }
            n += 0x2c;
            if r_slot100 {
                n += 0xc;
            } else {
                n += 8;
                if version >= 0x77 {
                    n += 8;
                }
            }
        }
    }
    n
}

// ---- G019:240 — リスト走査: it が無いか found なら打ち切り、
// (c, a, b) が一致したら found=1。
pub struct Node240 {
    pub item: Option<(i32, i32, i32)>, // (a, b, c)
}
pub fn row240_search(nodes: &[Node240], a: i32, b: i32, c: i32) -> i32 {
    let mut found = 0i32;
    for n in nodes {
        let it = &n.item;
        if it.is_none() || found != 0 {
            break;
        }
        let (ia, ib, ic) = it.unwrap();
        if ic == c && ia == a && b == ib {
            found = 1;
        }
    }
    found
}

