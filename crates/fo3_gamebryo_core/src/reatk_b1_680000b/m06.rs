//! m06: 距離比較・鎖探索・リスト追加・値接近・ピック群。
use crate::reatk_b1_680000b::Log;

/// 0x0068d860: プレイヤー位置からの距離で比較する qsort 比較関数。
pub fn cmp_distance_68d860(
    player: (f32, f32, f32),
    a: (f32, f32, f32),
    b: (f32, f32, f32),
    dist: &dyn Fn((f32, f32, f32), (f32, f32, f32)) -> f32,
) -> i32 {
    let da = dist(player, a);
    let db = dist(player, b);
    if da < db {
        -1
    } else if db < da {
        1
    } else {
        0
    }
}

/// 鎖の要素。
#[derive(Clone, Copy)]
pub struct NodeE {
    pub has_next: bool,
    pub data: Option<u32>,
}

/// 0x0068e650: テーブルが利用可能なら鎖を辿り、解決値が wanted と一致する要素の位置を返す。
/// 末尾番兵（次なし・データなし）で打ち切る。
pub fn find_node_68e650(
    available: bool,
    list_present: bool,
    nodes: &[NodeE],
    wanted: u32,
    resolve: &mut dyn FnMut(u32) -> u32,
) -> Option<usize> {
    if !available {
        return None;
    }
    if !list_present {
        return None;
    }
    for (i, node) in nodes.iter().enumerate() {
        if !node.has_next && node.data.is_none() {
            break;
        }
        if let Some(d) = node.data {
            if resolve(d) == wanted {
                return Some(i);
            }
        }
    }
    None
}

/// 0x00694bf0 の入力。
#[derive(Default)]
pub struct AddEntry2In {
    pub parent_present: bool,
    pub template_name: Option<&'static str>,
    pub name_override: Option<&'static str>,
    pub tile_has_faa: bool,
    pub text_present: bool,
    pub after: bool,
    pub flags: u32,
    /// 正典のリストボックスカウンタは 16 ビット幅で 65536 で巻き戻る
    pub count: u16,
    pub list_count_after: usize,
    pub visible: f32,
}

/// 0x00694bf0 の結果。
pub struct AddEntry2Out {
    pub placed: bool,
    pub fac_value: Option<u16>,
}

/// 0x00694bf0: リストボックスへ項目を追加する（00686800 と対の別実装）。
/// テンプレート名も上書き名も無ければ 0 を返す。
pub fn add_entry_694bf0(inp: &mut AddEntry2In, log: &mut Log) -> AddEntry2Out {
    let mut out = AddEntry2Out { placed: false, fac_value: None };
    if !inp.parent_present {
        return out;
    }
    if inp.template_name.is_none() && inp.name_override.is_none() {
        return out;
    }
    log.push("make_tile");
    if !inp.tile_has_faa {
        log.push("set_faa");
    }
    if inp.text_present {
        log.push("set_text");
    }
    if inp.after {
        log.push("insert_sorted");
        if inp.flags & 1 == 1 {
            log.push("call_630a80");
        }
    } else {
        log.push("insert_tail");
        if inp.flags & 1 == 1 {
            log.push("call_65f300");
            log.push("call_62ffa0");
        }
        let v = inp.count;
        inp.count = inp.count.wrapping_add(1);
        out.fac_value = Some(v);
        log.push("set_fac");
    }
    if inp.list_count_after == 1 && inp.visible > 0.0 {
        log.push("visible_link");
    }
    out.placed = true;
    out
}

/// 0x00697360: flag かつ index==0 の時だけ効果音の一時オブジェクトを作り、
/// unk118[index] へ加算、unk124[index] へ代入する。
pub fn apply_sound_offset_697360(
    index: usize,
    value: f32,
    value2: f32,
    flag: bool,
    unk118: &mut [f32],
    unk124: &mut [f32],
    log: &mut Log,
) {
    if flag && index == 0 {
        log.push("sound_temp");
    }
    unk118[index] = value + unk118[index];
    unk124[index] = value2;
}

/// 0x00697930: 3組の (現在, 目標, 速度) を時刻差分で目標へ近づけ（行き過ぎは目標で止める）、
/// 変化した組の対象へ回転を適用する。values は [現在×3, 目標×3, 速度×3]。
pub fn approach_values_697930(
    values: &mut [f32; 9],
    last_time: &mut f32,
    time: f32,
    targets_present: [bool; 3],
    log: &mut Log,
) {
    let delta = time - *last_time;
    let mut changed = [false; 3];
    for i in 0..3 {
        if values[3 + i] > values[i] {
            values[i] += values[6 + i] * delta;
            if values[i] > values[3 + i] {
                values[i] = values[3 + i];
            }
            changed[i] = true;
        }
        if values[3 + i] < values[i] {
            values[i] -= values[6 + i] * delta;
            if values[i] < values[3 + i] {
                values[i] = values[3 + i];
            }
            changed[i] = true;
        }
    }
    if targets_present[0] && changed[0] {
        log.push("rotate0");
    }
    if targets_present[1] && changed[1] {
        log.push("rotate1");
    }
    if targets_present[2] && changed[2] {
        log.push("rotate2");
    }
    *last_time = time;
}

/// 0x00697b20 の入力。
#[derive(Default)]
pub struct PickIn {
    pub target_present: bool,
    pub nodes_present: [bool; 3],
    pub gate: bool,
    pub hit: Option<(bool, (f32, f32))>,
    pub factor: f32,
    pub scale: f32,
    pub mode_a: bool,
    pub mode_b: bool,
    pub node_hits: [bool; 3],
}

/// 0x00697b20 の結果。
pub struct PickOut {
    pub hit: bool,
    pub out_a: Option<f32>,
    pub out_b: Option<f32>,
    pub out_index: Option<i32>,
}

/// 0x00697b20: 対象へのピックで UV をスケールして返し、モード時は
/// 3ノードのピック結果から選択インデックスを決める。
pub fn pick_697b20(inp: &PickIn, stored: &mut i32, _log: &mut Log) -> PickOut {
    let mut out = PickOut { hit: false, out_a: None, out_b: None, out_index: None };
    if !inp.target_present {
        return out;
    }
    if inp.nodes_present.iter().any(|n| !n) {
        return out;
    }
    if inp.gate {
        if let Some((is_target, tc)) = inp.hit {
            if is_target {
                out.hit = true;
                // 正典: factor も scale も float 変数で、乗算は float
                out.out_a = Some(tc.0 * inp.factor);
                out.out_b = Some(inp.scale * tc.1);
            }
        }
        if inp.mode_a || inp.mode_b {
            let mut found = -1i32;
            for i in 0..3 {
                if inp.node_hits[i] {
                    if inp.mode_a {
                        *stored = i as i32;
                    } else {
                        found = i as i32;
                    }
                }
            }
            if inp.mode_b && found == *stored {
                out.out_index = Some(found + 1);
                *stored = -1;
            }
        }
    }
    out
}
