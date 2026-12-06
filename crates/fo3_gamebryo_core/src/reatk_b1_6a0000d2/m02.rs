//! その2: 配置データの読込と、依存症判定。
//! ストリーム転送は方向を断定せず転送イベントとして記録する。

/// 配置読込の入力（ストリームから読む値の seam）。
#[derive(Clone, Debug)]
pub struct LoadInput {
    pub version: u32,
    pub state_count: u16,
    pub player_pos: [f32; 3],
    pub default_rot: [f32; 4],
    pub read_pos: [f32; 3],
    pub read_rot: [f32; 4],
    pub read_count: u32,
}

/// 配置読込の結果。
#[derive(Clone, Debug, PartialEq)]
pub struct LoadOut {
    pub pos: [f32; 3],
    pub rot: [f32; 4],
    pub extra_present: bool,
    pub count: u32,
    pub ids: Option<Vec<u32>>,
    pub has_cc: bool,
}

/// 0x006aa740: リセットとサブ読込の後、版数に応じて位置/回転を読み、
/// 状態件数分の識別子配列を作り、版数 0x71 以上で追加項目を読む。
pub fn load_placement(
    a: i32,
    b: i32,
    inp: LoadInput,
    event: &mut dyn FnMut(&str),
) -> LoadOut {
    let _ = (a, b);
    event("reset");
    event("sub_load");
    event("xfer490:a4:4");
    event("xfer340:80:4");
    let mut out = LoadOut {
        pos: [0.0; 3],
        rot: [0.0; 4],
        extra_present: false,
        count: 0,
        ids: None,
        has_cc: false,
    };
    if inp.version >= 0x30 {
        event("xfer340:pos:12");
        out.pos = inp.read_pos;
        event("xfer490:rot:16");
        out.rot = inp.read_rot;
        event("xfer340:extra:4");
        out.extra_present = true;
    }
    if inp.version < 0x30 {
        out.pos = inp.player_pos;
        out.rot = inp.default_rot;
    }
    event("xfer360:count:4");
    out.count = inp.read_count;
    event("xfer340:state:2");
    if inp.state_count != 0 {
        let n = inp.state_count as usize;
        let mut ids = vec![0u32; n + 1];
        ids[0] = inp.state_count as u32;
        out.ids = Some(ids);
        event("xfer360:ids");
    }
    if inp.version >= 0x71 {
        event("xfer340:cc:4");
        out.has_cc = true;
    }
    out
}

/// 依存症判定のアイテム入力。
#[derive(Clone, Debug)]
pub struct AddictionItem {
    pub chance: f32,
    pub has_addiction: bool,
    pub has_effect: bool,
}

/// 依存症判定の入力（抵抗値・閾値・乱数結果の seam）。
#[derive(Clone, Debug)]
pub struct AddictionInput {
    pub item: Option<AddictionItem>,
    pub is_actor: bool,
    pub is_player: bool,
    pub resistance: f32,
    pub threshold: f32,
    pub roll_mod: i32,
    pub already_shown: bool,
}

/// 0x006b77c0: アイテムの依存確率を抵抗値で補正し、乱数ロールで判定して、
/// プレイヤーへの初回通知のときだけ真を返す。
pub fn addiction_check(inp: AddictionInput, event: &mut dyn FnMut(&str)) -> bool {
    let mut chance = inp.item.as_ref().map(|i| i.chance).unwrap_or(0.0);
    let item = match &inp.item {
        Some(i) => i,
        None => return false,
    };
    if !item.has_addiction || chance == 0.0 {
        return false;
    }
    if !inp.is_actor {
        return false;
    }
    if item.has_effect {
        if inp.resistance <= inp.threshold {
            return false;
        }
        chance = (inp.resistance - inp.threshold) / 100.0;
    }
    event("apply_chance");
    let roll = inp.roll_mod;
    if chance * 100.0 <= roll as f32 {
        event("clear_flag");
        return false;
    }
    let show = inp.is_player && !inp.already_shown;
    if item.has_effect {
        event("apply_effect");
    }
    event("cast_addiction");
    event("link");
    if show {
        event("notify");
        event("message");
        event("sound_mod");
        return true;
    }
    false
}
