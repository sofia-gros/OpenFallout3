//! 007c1090〜007c33c0 区間: 発射体まわりの構築・保存・命中計算の下書き。
//! 未モデル化の呼び出し先は CallLog への記録で置き換え、呼び出し順を保存する。

use crate::b121::common::{CallLog, Vec3};

/// 発射体の共通モデル（この区間の複数関数が共有するフィールド）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Proj {
    pub f140: f32,
    pub f144: f32,
    pub type_tag: u32,
    pub flags: u32,
}

/// 行2: 引数つき構築。基底構築シームの後、2つの float を 0 にし、種別に 0x40 を置く。
pub fn va007c1090_ctor(log: &mut CallLog, arg: i32) -> Proj {
    log.call1("base_ctor", arg);
    Proj { f140: 0.0, f144: 0.0, type_tag: 0x40, flags: 0 }
}

/// 行3: 6引数構築。基底構築シームへ全引数を渡し、その後に同上の初期化を行う。
pub fn va007c10d0_ctor(log: &mut CallLog, a0: i32, a1: i32, a2: i32, params: i32, a6: f32, a7: f32) -> Proj {
    log.0.push(format!("base8280({},{},{},{},{},{})", a0, a1, a2, params, a6, a7));
    Proj { f140: 0.0, f144: 0.0, type_tag: 0x40, flags: 0 }
}

/// 行4: フラグを (flags & !0x33) | 0x188 に書き換え、再計算シームの結果を返す。
pub fn va007c1140_recalc(p: &mut Proj, log: &mut CallLog) -> i32 {
    p.flags = (p.flags & !0x33u32) | 0x188;
    log.call("recalc_refresh");
    0
}

/// 行5: 保存。基底保存シームの後、f140 と f144 を各4バイトで書く。
pub fn va007c1160_save(p: &Proj, log: &mut CallLog) {
    log.call("base_save");
    log.0.push(format!("write(f140={},4,0)", p.f140));
    log.0.push(format!("write(f144={},4,0)", p.f144));
}

/// 行6: 読込。基底読込シームの後、2つの値を各4バイトで読む（読込値はシーム供給）。
pub fn va007c11a0_load(p: &mut Proj, log: &mut CallLog, read: &mut dyn FnMut() -> f32) {
    log.call("base_load");
    p.f140 = read();
    log.call("read(v140,4)");
    p.f144 = read();
    log.call("read(v144,4)");
}

/// 行7の入力モデル。
#[derive(Clone, Debug, Default)]
pub struct TickCtx {
    pub flags08: u32,
    pub has_parent_link: bool,
    pub parent_rot: crate::b121::common::Mat3,
    pub parent_pos: Vec3,
    pub node_present: bool,
    pub node_rot: crate::b121::common::Mat3,
    pub node_pos: Vec3,
    pub unk140: f32,
    pub unk84: bool,
    pub unk80: bool,
    pub unk88: bool,
}

/// 行7: 発射体の時間進行。bit5 が立っていれば即帰る。親の回転・位置をノードへ写し、
/// unk140 の値で分岐し、最後に dt を加算して 1.0 超過で終了シームを呼ぶ。
pub fn va007c1210_tick(s: &mut TickCtx, dt_in: f32, log: &mut CallLog) {
    if ((s.flags08 >> 5) as u8) & 1 == 1 {
        return;
    }
    let parent = s.has_parent_link;
    let node = s.node_present;
    if parent && node {
        let prod = s.parent_rot; // 回転の積はシーム側の値として扱う（行列積は未モデル化）
        s.node_rot = prod;
        log.call("apply_rotation");
        s.node_pos = s.parent_pos;
        log.call("apply_position");
    }
    let mut dt = dt_in;
    if s.unk140 == 0.0 {
        log.call("v328");
        log.call1("base_tick", dt);
    }
    if s.unk140 == 0.0 {
        log.call("register_node");
        log.call("set_bit(false)");
    } else if s.unk140 > 0.3 {
        log.call("set_bit(true)");
        log.call("unregister_node");
    }
    dt += s.unk140;
    s.unk140 = dt;
    if dt > 1.0 {
        if (!s.unk84 && !s.unk80) || s.unk88 {
            log.call("finish_tick");
        }
    }
}

/// 行8の判定材料。
pub struct AddCtx {
    pub gate_ok: bool,
    pub contains: bool,
    pub add_ok: bool,
    pub ref_is_actor: bool,
    pub ref_present: bool,
}

/// 行8: 追加可否。ゲート失敗で false、未含有なら追加シームの成否、
/// 含有済みで対象がアクターなら false、それ以外は true。
pub fn va007c13d0_try_add(c: &AddCtx, log: &mut CallLog) -> bool {
    if !c.gate_ok {
        return false;
    }
    if !c.contains {
        log.call("add_entry");
        if !c.add_ok {
            return false;
        }
    } else if c.ref_present && c.ref_is_actor {
        return false;
    }
    true
}

/// 行9のノードモデル（木構造の再帰最大値探索）。
pub struct NodeC {
    pub is_kind_a: bool,
    pub children: Vec<NodeC>,
    pub child_is_kind_b: Vec<bool>,
    pub child_val24: Vec<f32>,
    pub sub_list: Vec<NodeC>,
    pub has_sub_list: bool,
}

/// 行9: ノード木から最大値を探す再帰関数。種別Aのノードでは子を走査して
/// 種別Bの子の値を拾い（0.0 でない値が見つかるまで）、部分リストへ再帰する。
pub fn va007c1460_max(node: Option<&NodeC>) -> f32 {
    let mut result = 0.0f32;
    if let Some(node) = node {
        if node.is_kind_a {
            let mut i = 0usize;
            loop {
                if i >= node.children.len() {
                    break;
                }
                if i < node.child_is_kind_b.len() && node.child_is_kind_b[i] {
                    result = node.child_val24[i];
                }
                i += 1;
                if result != 0.0 {
                    break;
                }
            }
        }
        if node.has_sub_list {
            for elem in &node.sub_list {
                let v = va007c1460_max(Some(elem));
                if v > result {
                    result = v;
                }
            }
        }
    }
    result
}

/// 行10: ノード更新→逆行列（失敗時はゼロ化）→行列合成→探索値×定数シーム値。
pub fn va007c1550_update(
    has_node: bool,
    has_other: bool,
    inverse_ok: bool,
    search_value: f32,
    scale_const: f32,
    log: &mut CallLog,
) -> Option<f32> {
    if !has_node {
        return None;
    }
    if has_other {
        log.call("node_update(t=0,flags=0)");
        if !inverse_ok {
            log.call("inverse_zero");
        }
        log.call("compose_matrix");
    }
    Some(search_value * scale_const)
}

#[cfg(test)]
#[path = "m01_proj_a_tests.rs"]
mod tests;
