//! 50–99行帯その5: アクション／効果の分岐処理。
//! 大域値は seam（状態フィールド・引数）として受け取る。

/// 0x006bb530 のアクション状態。
pub struct ActionTick {
    pub skip: bool,
    pub has_actor: bool,
    pub in_cell_ok: bool,
    pub amount: f32,
    pub is_player: bool,
    pub timer: f32,
    pub setting_a: f32,
    pub setting_b: f32,
}

/// 0x006bb530: skip が立っていれば落として戻る。アクタがあれば、
/// セル条件が成立すれば set(false) し、プレイヤーなら timer = setting_a。
/// そうでなければ amount を求めて set(amount>0.01) し、プレイヤーで
/// amount>0.01 のとき amount*delta を適用し、timer が負なら通知して
/// timer = setting_b、timer が最大値なら timer = setting_a、最後に timer -= delta。
pub fn action_tick(state: &mut ActionTick, delta: f32, mut ev: impl FnMut(&str)) {
    if state.skip {
        state.skip = false;
        return;
    }
    if state.has_actor {
        if state.in_cell_ok {
            ev("set:false");
            if state.is_player {
                state.timer = state.setting_a;
                ev(&format!("timer:={}", state.setting_a));
            }
        } else {
            let amount = state.amount;
            ev(&format!("set:{}", amount > 0.01));
            if state.is_player && amount > 0.01 {
                ev(&format!("apply:{}", amount * delta));
                if state.timer < 0.0 {
                    ev("notify");
                    state.timer = state.setting_b;
                    ev(&format!("timer:={}", state.setting_b));
                } else if state.timer == f32::MAX {
                    state.timer = state.setting_a;
                    ev(&format!("timer:={}", state.setting_a));
                }
                state.timer -= delta;
            }
        }
    }
}

/// 0x006bb390 の結果。
#[derive(Debug, PartialEq)]
pub enum ModelOutcome {
    None,
    Kept,
    Created,
    Destroyed,
}

/// 0x006bb390: model が無い、source が無い、kind!=4 のいずれかなら何もしない。
/// enable: リストがあり未準備ならそのまま。リストがあれば解放してから、
/// オブジェクトを作り開始できれば登録、できなければ破棄する。
/// disable: リストの全項目を終了させ、解放して除去通知を行う。
/// list_state: 0=無し, 1=未準備, 2=あり。
pub fn set_effect_model(
    enable: bool, has_model: bool, has_source: bool, kind: i32, list_state: u8,
    start_ok: bool, mut ev: impl FnMut(&str),
) -> ModelOutcome {
    if !has_model || !has_source || kind != 4 {
        return ModelOutcome::None;
    }
    if enable {
        if list_state == 1 {
            return ModelOutcome::Kept;
        }
        if list_state == 2 {
            ev("release");
        }
        ev("create");
        if start_ok {
            ev("register");
            return ModelOutcome::Created;
        }
        ev("destroy");
        return ModelOutcome::Destroyed;
    }
    if list_state != 0 {
        ev("finish:all");
        ev("release");
        ev("remove");
    }
    ModelOutcome::None
}

/// 0x006bce80: Bit1 が立てば、アクタと unk1c>0 の条件で
/// m = adjust(-unk1c) + unk1c を求め、種別 0x10 のとき頭打ち条件で m += 1、
/// m が 0 でなければ適用する。その後 v60(actor, -unk1c, -1) を呼び、
/// アクタのチェックが真で kind が 0x10/7 のときステータスを打ち消す。
/// unk48==0x36 かつ Bit2 が立てばプロセス処理とプレイヤー処理を行う。
#[allow(clippy::too_many_arguments)]
pub fn dispel_effect(
    bit1: bool, bit2: bool, has_actor: bool, unk1c: f32, adjust_result: f32,
    v5c_kind: i32, health: f32, unk48: i32, stat_value: f32, check_ok: bool,
    has_process: bool, is_player: bool, mut ev: impl FnMut(&str),
) {
    if bit1 {
        if has_actor && unk1c > 0.0 {
            let mut m = adjust_result + unk1c;
            if v5c_kind == 0x10 && health + m <= unk1c + 1.0 {
                m += 1.0;
            }
            if m != 0.0 {
                ev(&format!("apply:{}:{}", unk48, m));
            }
        }
        ev(&format!("v60:{}", -unk1c));
        if has_actor && check_ok && (unk48 == 0x10 || unk48 == 7) {
            if stat_value > 0.0 {
                ev(&format!("counter:{}", -stat_value));
            }
        }
    }
    if unk48 == 0x36 && bit2 {
        if has_actor && has_process {
            ev(&format!("proc:{}", unk1c));
        }
        if has_actor && is_player {
            ev("player");
        }
    }
}

/// 0x006bcda0: blocked なら戻る。f18、f20>0、unk2c が 4/1 のいずれも無ければ戻る。
/// vf60(actor, f1c*amount, -1) を呼び、unk48==7 かつ f1c<0 かつ
/// ステータス値<=1.0 のとき、caster 引数（無ければ 0）で二次適用する。
#[allow(clippy::too_many_arguments)]
pub fn apply_amount_gated(
    blocked: bool, flag18: bool, f20: f32, unk2c: i32, unk48: i32, amount: f32,
    f1c: f32, caster: Option<i32>, stat: Option<f32>, mut ev: impl FnMut(&str),
) {
    if blocked {
        return;
    }
    if !(flag18 || f20 > 0.0 || unk2c == 4 || unk2c == 1) {
        return;
    }
    ev(&format!("vf60:{}", f1c * amount));
    if unk48 != 7 {
        return;
    }
    if !(f1c < 0.0) {
        return;
    }
    match stat {
        Some(v) if v <= 1.0 => {}
        _ => return,
    }
    ev(&format!("secondary:{}", caster.unwrap_or(0)));
}

/// 0x006bcaa0: first と second の両方が真なら即座に確定する。
/// どちらか一方なら値を反転し、再計算 seam の結果があればそれに置き換える。
/// 最後は常に確定する。確定後の値を返す。
pub fn negate_value(
    value: f32, first: bool, second: bool, recalc: Option<f32>,
    mut ev: impl FnMut(&str),
) -> f32 {
    let mut value = value;
    if !(first && second) && (first || second) {
        value = -value;
        if let Some(r) = recalc {
            ev("recalc");
            value = r;
        }
    }
    ev("commit");
    value
}

/// 0x006a58f0: source からアクタを得て基底処理を行う。アクタがあり
/// ゲート条件（大域フラグとカウント>=2）がそろえば、値をクランプして
/// 補間した結果を適用し、そうでなければ fallback を呼ぶ。
/// クランプ下限/上限は未同定の大域定数のため seam で受ける。
pub fn actor_value_apply(
    has_actor: bool, gate_ok: bool, value: f32, rand_a: f32, rand_b: f32,
    clamp_lo: f32, clamp_hi: f32, mut ev: impl FnMut(&str),
) {
    ev("base");
    if has_actor {
        if gate_ok {
            ev("set:1");
            let x = value / 100.0;
            let y = if x < clamp_lo { 0.0 } else { x };
            let z = if y > clamp_hi { 1.0 } else { y };
            let t = 1.0 - z;
            let result = rand_a + (rand_b - rand_a) * ((t - 0.0) / (1.0 - 0.0));
            ev(&format!("interp:{}", result));
        } else {
            ev("fallback");
        }
    }
}

/// 0x006a9a80: 基底処理と構築、リンク通知を行う。unka4!=2 で基底サウンドが
/// あれば差し替える。ノードがあればスケールを設定する。ノードと基底ライトが
/// あればライトを作り、unka4==2 ならシーケンス開始時刻でフェードを設定する。
#[allow(clippy::too_many_arguments)]
pub fn init_effect_scene(
    unka4: i32, base_has_sound: bool, sound_playing: bool, has_node: bool,
    has_light: bool, speed: f32, seq_start: f32, seq_factor: f32,
    mut ev: impl FnMut(&str),
) {
    ev("base");
    ev("ctor");
    ev("link");
    if unka4 != 2 && base_has_sound {
        if sound_playing {
            ev("sound:stop");
        }
        ev("sound:new");
    }
    if has_node {
        ev(&format!("scale:{}", speed.abs()));
    }
    if has_node && has_light {
        ev("light:new");
        if unka4 == 2 {
            ev(&format!("fade:{}", seq_start * seq_factor));
        }
    }
}

/// 0x006a9100: ノードがあればスケール（speed の絶対値）、位置、回転を設定し
/// 後処理を呼ぶ。マネージャとシーケンスがあれば開始し update を呼ぶ。
/// update の時刻は (現在時刻 - 0.10000000149011612) を f32 にしたもの。
pub fn setup_node_sequence(
    has_node: bool, has_sequence: bool, speed: f32, now: f64, mut ev: impl FnMut(&str),
) {
    if has_node {
        ev(&format!("scale:{}", speed.abs()));
        ev("pos");
        ev("rot");
        ev("post");
        if has_sequence {
            ev("seq:start");
            let time = (now - 0.10000000149011612) as f32;
            ev(&format!("update:{}", time));
        }
    }
}

/// 0x006baea0: source と参照がそろわなければ戻る。位置と角度を写し、
/// 方向ベクトル (-sin(-pos.z), cos(-pos.z), 0)*64 で効果を生成し名前を設定、
/// 時刻を取得する。未開始でサウンドがあれば開始する。時刻を返す。
pub fn summon_effect(
    has_source: bool, has_ref: bool, _pos: [f32; 3], started: bool, has_sound: bool,
    time_value: f32, mut ev: impl FnMut(&str),
) -> Option<f32> {
    if !has_source {
        return None;
    }
    if !has_ref {
        return None;
    }
    ev("spawn");
    ev("name");
    if !started && has_sound {
        ev("sound");
    }
    Some(time_value)
}

/// 0x006a4560: unk48 とアクタがそろえば、部品がそろい文字列が空でなければ
/// シーンを取得し、種別が 4 でなければ所要時間を求め、モデルが異なれば
/// アンロードする。そろわなければ解除(0) を呼ぶ。
pub fn quest_effect_update(
    has_unk48: bool, has_actor: bool, has_parts: bool, str_len: i32,
    has_scene: bool, kind: i32, model_differs: bool, mut ev: impl FnMut(&str),
) {
    if has_unk48 && has_actor {
        if has_parts && str_len > 0 {
            if kind != 4 {
                if has_scene {
                    ev("time");
                }
            } else {
                ev("zero");
            }
            if model_differs {
                ev("unload");
            }
        }
        return;
    }
    ev("off:0");
}

/// 0x006bcb50: caster がプレイヤーの対象でなければ戻る。分類A/B のいずれかで、
/// チェックが真、アイテム種別が 4 でないことを確認し、Flag2 が立てば
/// 吸収済みかどうかで文言を変えて通知する。
pub fn notify_absorb(
    caster_is_player: bool, is_class: bool, check_ok: bool, item_type: i32,
    flag2: bool, flag1: bool, enabled: bool, mut ev: impl FnMut(&str),
) {
    if !caster_is_player {
        return;
    }
    if is_class {
        if !check_ok {
            return;
        }
        if item_type == 4 {
            return;
        }
        if flag2 {
            let drained = flag1 || enabled;
            ev(if drained { "msg:drained" } else { "msg:plain" });
        }
    }
}
