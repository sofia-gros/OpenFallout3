//! その5: シェーダ生成・範囲効果・参照更新。

#[derive(Clone, Debug)]
pub struct HitCtorInput {
    pub shader: Option<u32>,
    pub target_is_player: bool,
    pub player_node: bool,
    pub player_flags: u32,
    pub owner_list: Vec<(bool, Option<u32>)>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct HitCtorOut {
    pub shader: Option<u32>,
    pub is_player: bool,
}

/// 0x006b5ae0: 基底生成後、シェーダを引数の先頭要素から取り、諸フィールドを初期化。
/// 対象がプレイヤーなら、そのノードがあり flags&1 が立っていないときに is_player。
/// シェーダの所有者リストを末尾番兵までたどって各要素を読み込む。
pub fn construct_shader_hit(inp: HitCtorInput, event: &mut dyn FnMut(&str)) -> HitCtorOut {
    event("base_ctor");
    event("init_fields");
    let is_player = if inp.target_is_player {
        inp.player_node && (inp.player_flags & 1) == 0
    } else {
        false
    };
    if inp.shader.is_some() {
        let n = inp.owner_list.len();
        for (i, (has_next, data)) in inp.owner_list.iter().enumerate() {
            let _ = has_next;
            let is_last = i + 1 == n;
            if is_last && data.is_none() {
                break;
            }
            if data.is_some() {
                event("load_entry");
            }
        }
    }
    HitCtorOut { shader: inp.shader, is_player }
}

#[derive(Clone, Copy, Debug)]
pub struct EffectLink {
    pub target_present: bool,
    pub check: bool,
    pub other: bool,
}

/// 0x006a5730: 基底更新の後、リンク先の対象があれば対象有無を調べ直し
/// (対象取得の副作用呼び出しを含む)、check/other のどちらか成立か
/// 対象が無い場合に除去を呼ぶ。
pub fn effect_tick_check(elapsed: f32, link: Option<EffectLink>, event: &mut dyn FnMut(&str)) {
    let _ = elapsed;
    event("base_tick");
    if let Some(l) = link {
        event("get_actor");
        let missing = !l.target_present;
        if l.target_present {
            event("get_target_again");
        }
        if l.check || l.other || !missing {
            event("remove");
        }
    }
}

#[derive(Clone, Copy, Debug)]
pub struct RefNodeInput {
    pub root: bool,
    pub unk_b0: f32,
    pub rot: (f32, f32, f32),
    pub name_found: bool,
    pub holder: bool,
    pub seq_found: bool,
    pub clock: f64,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RefNodeOut {
    pub scale: f32,
    pub upd_time: f32,
}

/// 0x006b0b80: ルートが無ければ早期 return。scale=|保持値|、位置をコピーし、
/// 回転行列は (z,x,y) の順で構築する。名前引きで対象があれば適用関数を呼ぶ。
/// holder が無ければ return、列が無ければ return。時刻リセット、列開始、
/// フラグ |=8、列フィールドへ最小値、更新構造体 (時刻=大域時計-0.1, 先頭のみ true)
/// でルートを更新する。
pub fn refresh_reference_node(inp: RefNodeInput, event: &mut dyn FnMut(&str)) -> Option<RefNodeOut> {
    if !inp.root {
        return None;
    }
    let scale = inp.unk_b0.abs();
    event("set_transform");
    event("update_root");
    if inp.name_found {
        event("apply_named");
    }
    if !inp.holder {
        return None;
    }
    if !inp.seq_found {
        return None;
    }
    event("reset_time");
    event("start_seq");
    event("set_flag8");
    let upd_time = (inp.clock - 0.1) as f32;
    event("update_with_time");
    Some(RefNodeOut { scale, upd_time })
}

#[derive(Clone, Copy, Debug)]
pub struct AreaTarget {
    pub id: u32,
    pub eligible: bool,
    pub active: bool,
    pub distance: f32,
    pub blocked: bool,
    pub flagged: bool,
    pub filter_ok: bool,
}

#[derive(Clone, Debug)]
pub struct AreaInput {
    pub flags: u32,
    pub magnitude_raw: f32,
    pub radius_mult: f32,
    pub radius_scale: f32,
    pub extent_mult: f32,
    pub counter: u16,
    pub world_flags: u32,
    pub hits: Vec<Option<u32>>,
    pub targets: Vec<AreaTarget>,
    pub player: Option<AreaTarget>,
    pub self_id: Option<u32>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct AreaOut {
    pub radius: f32,
    pub magnitude: f32,
    pub bounds_id: u32,
    pub counter: u16,
    pub applied: Vec<u32>,
}

/// 0x006ae960: flags の bit29 が立っていなければ何もしない。
/// radius=大きさ*大域倍率*半径倍率、>0 のときだけ進む。大きさを seam で計算し、
/// 範囲ボックスを作り、カウンタを +1 して 0 なら 10 に直し ID=(counter<<16)|0x29。
/// ワールドで問い合わせてヒット全件に適用し、問い合わせを閉じる。
/// 次にリストをたどり (要素が無ければ打ち切り)、適格・有効・距離<=radius・
/// 非ブロック・非フラグ・フィルタ通過の対象へ適用する (自分は除外)。
/// 最後にプレイヤーにも同じ判定で適用する。
pub fn area_effect_apply(
    inp: AreaInput,
    magnitude_fn: impl Fn(&AreaInput) -> f32,
    event: &mut dyn FnMut(&str),
) -> AreaOut {
    let mut out = AreaOut::default();
    if ((inp.flags >> 29) as u8) & 1 == 0 {
        return out;
    }
    let radius = inp.magnitude_raw * inp.radius_mult * inp.radius_scale;
    out.radius = radius;
    if radius <= 0.0 {
        return out;
    }
    out.magnitude = magnitude_fn(&inp);
    let _extent = radius * inp.extent_mult;
    event("build_bounds");
    let mut counter = (inp.counter.wrapping_add(1)) & 0xffff;
    if counter == 0 {
        counter = 10;
    }
    out.counter = counter;
    out.bounds_id = ((counter as u32) << 16) | 0x29;
    event(if inp.world_flags & 1 != 0 { "query:group" } else { "query:global" });
    for hit in &inp.hits {
        if let Some(id) = hit {
            out.applied.push(*id);
            event("apply_hit");
        }
    }
    event("close_query");
    for t in &inp.targets {
        if Some(t.id) == inp.self_id {
            continue;
        }
        if t.eligible && t.active && t.distance <= radius && !t.blocked && !t.flagged && t.filter_ok {
            out.applied.push(t.id);
            event("apply_target");
        }
    }
    if let Some(p) = &inp.player {
        if Some(p.id) != inp.self_id
            && p.active
            && p.distance <= radius
            && !p.blocked
            && !p.flagged
            && p.filter_ok
        {
            out.applied.push(p.id);
            event("apply_player");
        }
    }
    out
}

#[derive(Clone, Copy, Debug)]
pub struct OtherActor {
    pub target_present: bool,
    pub check_blocked: bool,
}

/// 0x006a6f30: リンク先と供給元が両方そろったときだけ進む。
/// 対象があれば対象へ適用して applied=1。無ければチェックが不成立のときに
/// リセットしてから全引数付きで適用し applied=1。
pub fn apply_other_to_actor(
    actor: Option<OtherActor>,
    other: Option<u32>,
    event: &mut dyn FnMut(&str),
) -> i32 {
    let mut applied = 0;
    if let (Some(a), Some(_o)) = (actor, other) {
        if a.target_present {
            event("apply_to_target");
            applied = 1;
        } else if !a.check_blocked {
            event("reset_actor");
            event("apply_full");
            applied = 1;
        }
    }
    applied
}
