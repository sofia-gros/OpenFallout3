//! 0x006ab8b0: ビーム効果の更新。基底呼び出しの後、visual があれば出所に応じて
//! id を解決して packed 値を設定する（フォールバックは大域カウンタの循環採番、
//! 0 は 10 に置換）。packet があれば node へ位置／回転を移し、対象の有無で
//! 照準回転か状態固定かを行い、最後にリスト通知と packet 解放を行う。

use crate::reatk_b1_6a0000e2::common::f;

#[derive(Clone, Copy, Debug)]
pub struct LookupRes {
    /// 検索成功時に得られる packed id の上位値（出所ごとの差は入力側で吸収）。
    pub packed_high: u32,
}

#[derive(Clone, Copy, Debug)]
pub enum BeamSource {
    Actor {
        /// actor から直接選ばれた対象（無ければ None）。
        picked: Option<i32>,
        /// picked の packed id 上位値。
        picked_high: u32,
        /// picked が無い場合の検索結果。
        lookup: Option<LookupRes>,
    },
}

#[derive(Clone, Debug)]
pub struct BeamPacket {
    pub pos: [f32; 3],
    pub unk1c: i32,
    pub has_node: bool,
    /// 照準対象の world 座標（対象が無ければ None）。
    pub target: Option<[f32; 3]>,
    /// 自分（ビーム発生源）の world 座標。
    pub self_pos: [f32; 3],
    /// 制御側フラグ（対象無し分岐の状態固定条件）。
    pub ctrl_flag: bool,
    pub unk80: i32,
    /// (formId, 解決できたか) のリスト。
    pub list: Vec<(u32, bool)>,
}

#[derive(Clone, Debug)]
pub struct BeamInput {
    pub a: i32,
    pub b: i32,
    pub has_visual: bool,
    /// visual 自身の filter 値（packed 下位の出所）。
    pub visual_flags: u32,
    pub source: Option<BeamSource>,
    pub self_lookup: Option<LookupRes>,
    /// 大域カウンタの現在値（フォールバック採番で書き戻る）。
    pub counter: u32,
    /// 汎用 id 関数の戻り値（seam）。
    pub generic_id: u32,
    /// packet の発生源 actor が player か（timer 加算の判定）。
    pub who_is_player: bool,
    /// 大域タイマ加算値と自タイマ現在値。
    pub timer_global: f32,
    pub timer: f32,
    /// 状態フィールドの現在値（対象無し分岐で読まれ、2 に固定され得る）。
    pub unk_a4: i32,
    pub packet: Option<BeamPacket>,
}

#[derive(Clone, Copy, Debug, Default)]
pub struct BeamOutcome {
    pub counter: u32,
    pub timer: f32,
    pub state_a4: i32,
}

pub fn beam_update(inp: &BeamInput, mut ev: impl FnMut(String)) -> BeamOutcome {
    let mut out = BeamOutcome { counter: inp.counter, timer: inp.timer, state_a4: inp.unk_a4 };
    ev(format!("base:{},{}", inp.a, inp.b));
    if inp.has_visual {
        let id: u32 = match &inp.source {
            Some(BeamSource::Actor { picked, picked_high, lookup }) => {
                if picked.is_some() {
                    *picked_high
                } else {
                    match lookup {
                        Some(l) => l.packed_high,
                        None => inp.generic_id,
                    }
                }
            }
            None => match &inp.self_lookup {
                Some(l) => l.packed_high,
                None => {
                    let mut id = (inp.counter + 1) & 0xffff;
                    out.counter = id;
                    if id == 0 {
                        id = 10;
                        out.counter = id;
                    }
                    id
                }
            },
        };
        let low = (inp.visual_flags & 0xff80) | 7;
        ev(format!("visual:set_packed:{}", (id << 16) | low));
    }
    if !inp.who_is_player {
        out.timer = inp.timer_global + inp.timer;
        ev("timer:update".to_string());
    }
    let packet = match &inp.packet {
        Some(p) => p,
        None => return out,
    };
    if packet.has_node {
        ev("node:pos".to_string());
        ev("node:rot_from_packet".to_string());
        let aimed = inp.unk_a4 != 0;
        if let Some(target) = packet.target {
            let d = [
                target[0] - packet.pos[0],
                target[1] - packet.pos[1],
                target[2] - packet.pos[2],
            ];
            let xy = (d[0] as f64) * (d[0] as f64) + (d[1] as f64) * (d[1] as f64);
            let dist = ((xy + (d[2] * d[2]) as f64) as f32).sqrt();
            ev(format!("ctrl:range:{},{},{},{}", packet.unk1c, f(dist), packet.unk80, aimed as i32));
            let hyp = (xy as f32).sqrt();
            let yaw = (d[0] as f64).atan2(d[1] as f64) as f32;
            let pitch = -((d[2] as f64).atan2(hyp as f64) as f32);
            ev(format!("node:aim_rot:{},{}", f(yaw), f(pitch)));
        } else {
            let d = [
                packet.pos[0] - packet.self_pos[0],
                packet.pos[1] - packet.self_pos[1],
                packet.pos[2] - packet.self_pos[2],
            ];
            let dist = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            ev(format!("ctrl:range:{},{},{},{}", packet.unk1c, f(dist), packet.unk80, aimed as i32));
            if packet.ctrl_flag || inp.unk_a4 == 2 {
                out.state_a4 = 2;
                if inp.has_visual {
                    ev(format!("visual:set_packed:{}", inp.visual_flags | 0x4000));
                }
            }
        }
    }
    for (form_id, resolved) in &packet.list {
        if *resolved {
            ev(format!("list:notify:{form_id}"));
        }
    }
    ev("queue:free_packet".to_string());
    out
}
