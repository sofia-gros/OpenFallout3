//! その1: 読込系と値計算。
//! 未同定の呼び先・大域値は seam（引数・クロージャ・イベント）として受け取る。

#[derive(Clone, Debug, PartialEq)]
pub struct RecInfo {
    pub form_id: u32,
    pub name: String,
    pub byte9: u8,
    pub int5: i32,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct BoundLoadOut {
    pub primary: bool,
    pub entries: [bool; 20],
    pub field_a0: Option<u32>,
    pub flag_a4: bool,
    pub extra_a8: Option<bool>,
}

/// 0x006a3c40: 基底読込の後、検証モード時のみタグ照合と時刻差ログを行い、
/// 本体1件＋配列20件を present フラグで読み、件数0の要素は破棄する。
/// version>=0x41 で追加2項目、>=0x6b で追加1項目を読む。
#[allow(clippy::too_many_arguments)]
pub fn load_bound_effect(
    debug_first: bool,
    tag: u32,
    rec: Option<RecInfo>,
    start_ts: u32,
    size: u16,
    present: [bool; 21],
    counts: [i32; 20],
    version: u8,
    debug_second: bool,
    ts2: u32,
    rec2: Option<RecInfo>,
    event: &mut dyn FnMut(&str),
) -> BoundLoadOut {
    event("base_load");
    let mut out = BoundLoadOut::default();
    if debug_first {
        event("read:tag:4");
        if tag != 0x424c_4f4b {
            if rec.is_some() {
                event("log:0x2da");
            }
        }
        event("read:timestamp");
        event("read:size:2");
    }
    event("read:present:1");
    if present[0] {
        out.primary = true;
        event("load:primary");
    }
    for i in 0..20 {
        event("read:present:1");
        if present[i + 1] {
            out.entries[i] = true;
            event("load:entry");
            if counts[i] == 0 {
                out.entries[i] = false;
                event("delete:entry");
            }
        }
    }
    out.flag_a4 = true;
    if version >= 0x41 {
        event("read:a0:4");
        out.field_a0 = Some(0);
        event("read:a4:1");
        out.flag_a4 = true;
    }
    if version >= 0x6b {
        event("read:a8:1");
        out.extra_a8 = Some(false);
    }
    if debug_second {
        event("read:timestamp");
        let base = (size as u32).wrapping_add(start_ts);
        if ts2 > base {
            event(&format!("log:0x302:over:{}", ts2 - base));
        } else if ts2 < base {
            event(&format!("log:0x302:under:{}", base - ts2));
        }
        let _ = rec2;
    }
    out
}

#[derive(Clone, Debug, Default)]
pub struct OwnerLoadInput {
    pub a: i32,
    pub b: i32,
    pub ac: i32,
    pub version: u8,
    pub count: u16,
    pub pairs: Vec<(i32, u8)>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct OwnerLoadOut {
    pub saved: i32,
    pub head: Vec<(i32, u8)>,
}

/// 0x006b07c0: 基底処理とスロット呼び出しの後、固定順で書込/読込を行い、
/// ac==1 のときだけ追加値を保存し、version>=0x71 で count 件を先頭へ積む。
pub fn load_owner_state(inp: OwnerLoadInput, event: &mut dyn FnMut(&str)) -> OwnerLoadOut {
    event("base");
    event("slot");
    event("pair");
    event("write:a0:4");
    event("write:80:4");
    event("write:a4:4");
    event("read:ac:4");
    event("write:b0:4");
    let mut out = OwnerLoadOut::default();
    if inp.ac == 1 {
        event("write:b:4");
        out.saved = inp.b;
    }
    if inp.version >= 0x71 {
        event("write:a8:4");
        event("read:count:2");
        for i in 0..(inp.count as usize) {
            if let Some(&(key, byte)) = inp.pairs.get(i) {
                event("read:key:4");
                event("write:byte:1");
                out.head.insert(0, (key, byte));
            }
        }
    }
    out
}

#[derive(Clone, Copy, Debug)]
pub struct CharacterView {
    pub blocked: bool,
    pub unavailable: bool,
    pub id: u16,
}

/// 0x006a7c60: 型変換が成功し、ブロックされず利用可能なら、保持値で適用判定する。
pub fn apply_if_eligible(
    character: Option<CharacterView>,
    value: f32,
    mut apply: impl FnMut(u16, f32) -> bool,
) -> bool {
    if let Some(c) = character {
        if !c.blocked && !c.unavailable {
            return apply(c.id, value);
        }
    }
    false
}

#[derive(Clone, Debug, PartialEq)]
pub struct Elem {
    pub kind_a: bool,
    pub kind_b: bool,
    pub f2c: f32,
    pub f48: f32,
    pub f18: f32,
    pub f40: f32,
}

#[derive(Clone, Debug, PartialEq)]
pub enum ArgNode {
    Leaf(Vec<Elem>),
    Group { flag: bool, children: Vec<ArgNode> },
}

/// 0x006b0a00: 倍率 x=第1値*g1, y=第2値*g2, z=第2値*g3 を先に計算する。
/// 種別Aの要素は f2c*=x、種別Bは f48*=x, f18*=z, f40=y*f40。
/// 種別でない引数はフラグが真のときだけ子へ再帰する。
pub fn scale_argument_tree(
    node: &mut ArgNode,
    is_kind_root: bool,
    first: f32,
    second: f32,
    globals: (f32, f32, f32),
) {
    let x = first * globals.0;
    let y = second * globals.1;
    let z = second * globals.2;
    scale_inner(node, is_kind_root, x, y, z);
}

fn scale_inner(node: &mut ArgNode, is_kind_root: bool, x: f32, y: f32, z: f32) {
    if is_kind_root {
        if let ArgNode::Leaf(elems) = node {
            for e in elems.iter_mut() {
                if e.kind_a {
                    e.f2c *= x;
                }
                if e.kind_b {
                    e.f48 *= x;
                    e.f18 *= z;
                    e.f40 = y * e.f40;
                }
            }
        }
    } else if let ArgNode::Group { flag, children } = node {
        if *flag {
            for child in children.iter_mut() {
                // 子要素の種別は各子の保持値で決まる（呼び出し側が Leaf/Group で表現）
                let child_is_leaf = matches!(child, ArgNode::Leaf(_));
                scale_inner(child, child_is_leaf, x, y, z);
            }
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct MenuInput {
    pub value: f32,
    pub flag: i8,
    pub holder: bool,
    pub info: bool,
    pub has_ref: bool,
    pub stats_scale: Option<f32>,
    pub queued: bool,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MenuOut {
    pub value: f32,
    pub flag: i8,
}

/// 0x006b3470: 基底表示の後、値とフラグを退避→スロット呼び出し→復元し、
/// holder があれば参照を解決して scale（stats 無しは -1）付きで投入する。
/// 最後に holder 解放と値 0 化は常に行う。
pub fn menu_refresh(inp: MenuInput, event: &mut dyn FnMut(&str)) -> MenuOut {
    event("load_form");
    let saved_value = inp.value;
    let saved_flag = inp.flag;
    event("slot48");
    let mut value = saved_value;
    let flag = saved_flag;
    if inp.holder {
        let has_ref = inp.info && inp.has_ref;
        if has_ref {
            let scale = inp.stats_scale.unwrap_or(-1.0);
            event("acquire");
            event(&format!("submit:{}", scale as i32));
            if inp.queued {
                event("delete_queue");
            }
        }
    }
    event("release");
    value = 0.0;
    event("set_value:0");
    MenuOut { value, flag }
}
