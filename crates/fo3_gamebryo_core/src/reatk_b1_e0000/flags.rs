//! フラグ判定・設定系の下書き群。

/// 0x004e68c0: switch で 0x3a..=0x40 のときだけ true、それ以外は false。
pub fn is_in_3a_40_range(value: i32) -> bool {
    matches!(value, 0x3a | 0x3b | 0x3c | 0x3d | 0x3e | 0x3f | 0x40)
}

/// 0x004e6af0: enabled なら 0x8000 を立て、そうでなければ落とす。
pub fn apply_flag_8000(flags: u32, enabled: bool) -> u32 {
    let value = flags;
    if enabled {
        value | 0x8000
    } else {
        value & 0xffff_7fff
    }
}

/// 0x004e6a90: set なら 0x40000 を立て、そうでなければ落とす。
pub fn apply_flag_40000(flags: u32, set: bool) -> u32 {
    let f = flags;
    if set {
        f | 0x40000
    } else {
        f & !0x40000u32
    }
}

/// 0x004e91a0 (mask=0x40) / 0x004e9180 (mask=0x100) の共通形:
/// type が 0x1c で、かつ flags に mask が立っていれば true。
pub fn pred_type1c_flag(type_id: u8, flags: u32, mask: u32) -> bool {
    let mut result = false;
    if type_id == 0x1c && (flags & mask) != 0 {
        result = true;
    }
    result
}

/// 0x004e69f0: typeID が 0x1c でないときだけ 0x100 を set/clear する。
pub fn apply_flag100_unless_type1c(type_id: u8, flags: u32, set: bool) -> u32 {
    let mut flags = flags;
    if type_id != 0x1c {
        let value = flags;
        if set {
            flags = value | 0x100;
        } else {
            flags = value & !0x100u32;
        }
    }
    flags
}

/// 0x004e6940: レコードのバイトが 0x1e でなければ 0、
/// そうでなければ (field08 >> 9) を 1 ビットに切り取って返す。
pub fn rec_bit9(rec_byte: u8, field08: u32) -> u8 {
    if rec_byte != 0x1e {
        return 0;
    }
    let mut r = (field08 >> 9) as u8;
    r &= 1;
    r
}

/// 0x004e6960: ノードのバイトが 0x22 でなければ false、
/// そうでなければ ((field08 >> 9) & 1) を真理値で返す。
pub fn node_bit9(node_byte: u8, field08: u32) -> bool {
    if node_byte != 0x22 {
        return false;
    }
    let bit = ((field08 >> 9) & 1) as u8;
    bit != 0
}

/// 0x004e8fe0: flags に 0x820 のどれかが立てば false。
/// type が 0x1c のときは (flags >> 23) の最下位ビットが立っても false。それ以外は true。
pub fn is_available(flags: u32, type_id: u8) -> bool {
    let flags_local = flags;
    if flags_local & 0x820 != 0 {
        return false;
    }
    if type_id == 0x1c {
        let shifted = flags_local >> 23;
        if (shifted as u8) & 1 != 0 {
            return false;
        }
    }
    true
}

/// 0x004ec110: base の type が 0x27、または flag が偽のときだけ seam を呼び、
/// その戻りが -1 でないことを返す。それ以外は seam を呼ばず false。
/// seam は未同定の callee (引数 flag、そのまま渡す)。
pub fn furniture_ok(base_type: u8, flag: bool, seam: &dyn Fn(bool) -> i32) -> bool {
    let mut result = false;
    if base_type == 0x27 || !flag {
        result = seam(flag) != -1;
    }
    result
}
