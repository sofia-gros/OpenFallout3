//! その1: 霧状投射物の更新と、効果の経過更新。
//! 未同定の呼び先・大域値は seam（引数・クロージャ・イベント）として受け取る。

/// 霧状投射物の保持状態（経過時刻・累積移動距離・フェード値）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct FogState {
    pub age: f32,
    pub total: f32,
    pub fade: f32,
}

/// 霧状投射物の更新入力（解決済みの判定値と大域定数の seam）。
#[derive(Clone, Debug)]
pub struct FogInput {
    pub threshold: f64,
    pub flag_bits: u32,
    pub has_ac: bool,
    pub height_value: f32,
    pub height_scale: f64,
    pub pos: [f32; 3],
    pub pos_after: [f32; 3],
    pub moved: bool,
    pub fade_rate: f32,
    pub dist_limit: f32,
    pub speed_limit: f64,
    pub zero_point: [f32; 3],
    pub unk80: f32,
    pub age_limit: f32,
    pub has_fader: bool,
    pub setting_active: bool,
    pub half_factor: f64,
    pub step_divisor: f32,
}

/// 0x006b0180: 経過が閾値以上なら有効化し、負でない経過について
/// 高さ判定・移動・経過加算・フェーダ更新・段階跨ぎ時の光源通知を行う。
pub fn fog_update(
    delta: f32,
    inp: FogInput,
    st: &mut FogState,
    event: &mut dyn FnMut(&str),
) {
    if (delta as f64) >= inp.threshold {
        event("activate");
    }
    if delta >= 0.0 {
        if !inp.has_ac {
            let bits = (inp.flag_bits >> 5) as u8;
            if bits & 1 != 0 {
                return;
            }
            let level = (inp.height_value as f64 * inp.height_scale) as f32;
            if inp.pos[2] <= level {
                event("place:current");
            }
            let fade = 1.0f32 - delta * inp.fade_rate;
            st.fade = fade;
            let before = inp.pos;
            event("move");
            if inp.moved {
                let after = inp.pos_after;
                event("store_pos");
                let dx = after[0] - before[0];
                let dy = after[1] - before[1];
                let dz = after[2] - before[2];
                let dist = (dx * dx + dy * dy + dz * dz).sqrt();
                let total = st.total + dist;
                st.total = total;
                if total > inp.dist_limit {
                    event("activate");
                }
                if ((dist / delta) as f64) < inp.speed_limit {
                    event("place:zero");
                }
            }
        }
        let old = st.age;
        let now = old + delta;
        st.age = now;
        if now > inp.age_limit {
            event("activate");
            return;
        }
        if inp.has_fader {
            event("fader");
        }
        if inp.setting_active {
            let half = (inp.age_limit as f64 * inp.half_factor) as f32;
            if st.age > half {
                let value = 1.0f32 - (st.age - half) / half;
                event(&format!("setting:{}", value));
            }
        }
        let old_step = (old / inp.step_divisor).floor() as i32;
        let new_step = (st.age / inp.step_divisor).floor() as i32;
        if old_step != new_step {
            let frac = (inp.age_limit - st.age) / inp.age_limit;
            if frac > 0.0 {
                event(&format!("light:{}", frac));
            }
        }
    }
}

/// 効果の保持状態。
#[derive(Clone, Debug, PartialEq)]
pub struct EffectState {
    pub flags: u32,
    pub unk44: bool,
    pub done: bool,
    pub started: bool,
    pub finished: bool,
    pub active: bool,
    pub eff_type: i32,
    pub age: f32,
    pub duration: f32,
    pub magnitude: f32,
    pub has_hits: bool,
    pub sound_active: bool,
}

/// 効果更新の入力（対象・設定・アイテム種別の解決済み seam）。
#[derive(Clone, Debug)]
pub struct EffectInput {
    pub is_player_ref: bool,
    pub player_check: bool,
    pub setting_no_start: bool,
    pub setting_query: bool,
    pub setting_done: bool,
    pub setting_dead_immune: bool,
    pub item_kind: i32,
    pub is_food: bool,
    pub global_registry: bool,
    pub target_is_actor: bool,
    pub actor_present: bool,
    pub actor_dead: bool,
}

/// 効果更新の出力（本体へ渡した更新時間）。
#[derive(Clone, Debug, PartialEq)]
pub struct EffectOut {
    pub update_time: f32,
}

/// 0x006a27e0: サブ更新の後、開始処理・経過のクランプ・遅延ヒット/音声の
/// 再処理・本体更新・終了判定を原典の順序で行う。
pub fn effect_update(
    elapsed: f32,
    inp: EffectInput,
    st: &mut EffectState,
    event: &mut dyn FnMut(&str),
) -> EffectOut {
    let mut out = EffectOut { update_time: 0.0 };
    if (st.flags & 0x80) != 0 || st.unk44 {
        event("tick_sub");
    }
    if elapsed > 0.0 && !st.done {
        let permanent = st.eff_type == 1 || st.eff_type == 4 || st.eff_type == 10;
        if !st.started && !st.finished && st.active {
            if inp.is_player_ref && inp.player_check {
                st.flags |= 0x20;
            } else {
                event("sound");
            }
            event("start");
            if !st.done && !st.finished {
                if (st.flags & 1) == 0 && !inp.setting_no_start {
                    if st.eff_type != 4 || (inp.setting_query && st.magnitude < 100.0) {
                        if st.eff_type == 4 {
                            st.flags |= 4;
                        }
                        let food = if inp.item_kind == 8 || inp.item_kind == 7 {
                            inp.is_food
                        } else {
                            false
                        };
                        if !food {
                            if inp.is_player_ref && inp.player_check {
                                st.flags |= 0x40;
                            } else {
                                if st.has_hits {
                                    event("hits_clear");
                                    st.has_hits = false;
                                }
                                if inp.global_registry {
                                    event("register_global");
                                } else {
                                    event("hits_create");
                                    st.has_hits = true;
                                }
                            }
                        }
                    }
                }
                st.started = true;
            }
        }
        if !st.done {
            let mut update_time = elapsed;
            if !permanent && (st.flags & 0x100) == 0 && st.age + update_time > st.duration {
                update_time = st.duration - st.age;
                st.age = st.duration;
            } else {
                st.age += elapsed;
            }
            out.update_time = update_time;
            if st.active {
                let deferred_hit = (st.flags & 0x40) != 0;
                let deferred_sound = (st.flags & 0x20) != 0;
                if (deferred_hit || deferred_sound) && inp.is_player_ref && !inp.player_check {
                    if deferred_hit {
                        if st.has_hits {
                            event("hits_clear");
                            st.has_hits = false;
                        }
                        event("hits_create");
                        st.has_hits = true;
                        st.flags &= !0x40;
                    }
                    if deferred_sound {
                        event("sound");
                        st.flags &= !0x20;
                    }
                }
                event("update");
            }
            if !permanent && (st.flags & 0x100) == 0 {
                if inp.setting_done {
                    st.done = true;
                } else if st.age >= st.duration {
                    st.done = true;
                }
            }
            if inp.target_is_actor
                && inp.actor_present
                && inp.actor_dead
                && !inp.setting_dead_immune
            {
                st.done = true;
            }
        }
    }
    if st.started && (st.done || !st.active) && !st.finished {
        event("finish");
        st.finished = true;
        if st.sound_active {
            event("sound_stop");
        }
    }
    out
}
