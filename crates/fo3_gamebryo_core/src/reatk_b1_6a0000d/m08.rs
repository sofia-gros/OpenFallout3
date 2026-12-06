//! その8: 衝突球保証・エミッタ更新・基底アクション・投射物移動。

#[derive(Clone, Copy, Debug)]
pub struct SphereRoot {
    pub has_named: bool,
    pub is_node: bool,
    pub scale: f32,
}

/// 0x006aa4b0: ルートが無いか名前付き子が既にあれば何もしない。
/// ノードなら radius=基本値*大域倍率/scale で球 (10,10) を作り名前を付け、
/// 大域ベクトルを移動量にし、材質を作って放射 0 で付け、子として attach して更新する。
pub fn ensure_collision_sphere(
    root: Option<SphereRoot>,
    base: f32,
    mult: f32,
    event: &mut dyn FnMut(&str),
) -> bool {
    let r = match root {
        Some(r) => r,
        None => return false,
    };
    if r.has_named {
        return false;
    }
    if !r.is_node {
        return false;
    }
    let radius = base * mult / r.scale;
    event(&format!("sphere:{}", radius));
    event("set_name");
    event("attach_material");
    event("attach_child");
    event("update_node");
    true
}

#[derive(Clone, Debug)]
pub struct EmitterState {
    pub ok_base: bool,
    pub has_actor: bool,
    pub actor_root: bool,
    pub elapsed: f32,
    pub done_flag: bool,
    pub special: bool,
    pub mult_proc: Option<u32>,
    pub proc_b4: f32,
    pub actor_b414: f32,
    pub health: f32,
    pub weights: Vec<f32>,
    pub counts: usize,
    pub fade_count: usize,
    pub fade: f32,
    pub fade2: f32,
    pub tail_present: bool,
    pub tail48: f32,
    pub tail38: f32,
}

fn clamp01(v: f32) -> f32 {
    if v < 0.0 {
        0.0
    } else if v > 1.0 {
        1.0
    } else {
        v
    }
}

/// 0x006b5020: 基底更新・対象・そのルートがそろわなければ false。
/// 経過へ dt を加算し、done を保持フラグで初期化してスロットを呼ぶ。
/// 特殊でない対象では倍率を求め (処理系があればその値、無ければ対象値、
/// 体力が>0 ならそれで割る)、健康チェック時は体力を 0.99 へ丸めて更新する。
/// 要素群がある場合は重み合計で残量を求め、各要素へ順に配分して更新する
/// (乱数 seam は原典の呼び出し順どおり各所で呼ぶ)。
/// フェード群がある場合は2つのフェードを [0,1] へ丸めて係数を全要素へ適用する。
/// 末尾対象があれば処理して2フィールドへ倍率を掛ける。
/// 保持フラグがあり done なら終了処理をして false、そうでなければ true。
#[allow(clippy::too_many_arguments)]
pub fn emitter_update(
    st: &mut EmitterState,
    dt: f32,
    event: &mut dyn FnMut(&str),
    rand: &mut dyn FnMut() -> i32,
) -> bool {
    if !st.ok_base || !st.has_actor || !st.actor_root {
        return false;
    }
    st.elapsed += dt;
    let mut done = st.done_flag;
    event("slot");
    let mut mult = 1.0f32;
    if !st.special {
        if st.mult_proc.is_some() {
            if st.health > 0.99 {
                // 健康丸め経路 (対象が処理系を持ち体力が上限超え)
                event("clamp_health");
            }
            mult = st.proc_b4;
        } else {
            mult = st.actor_b414;
        }
        if st.health > 0.0 {
            mult /= st.health;
        }
    }
    if st.counts > 0 {
        let mut total = 0.0f32;
        for i in 0..st.counts {
            let w = st.weights.get(i).copied().unwrap_or(0.0);
            total += w * (rand() as f32);
        }
        event("distribute");
        let mut left = total; // 残量は seam 側の計算結果で置換される対象 (下記注記参照)
        let _ = &mut left;
        // 原典: left = 対象の残量計算(total, dt, elapsed, done_flag)
        // ここでは total をそのまま残量として配分する (計算自体は対象側 seam)。
        for _ in 0..st.counts {
            let cnt = rand() as f32;
            let take = if left < cnt { left } else { cnt };
            left -= take;
            let _w = take / (rand() as f32);
            event("emit_one");
        }
        if left > 0.0 {
            done = false;
        }
        if st.fade_count > 0 {
            let t = dt / 1.0 + st.fade;
            st.fade = clamp01(t);
            if st.fade > 0.0 {
                done = false;
            }
            let t2 = dt / 1.0 + st.fade2;
            st.fade2 = clamp01(t2);
            event("fade_apply");
        }
    }
    if st.tail_present {
        event("tail_process");
        if st.tail48 > 0.0 || st.tail38 > 0.0 {
            done = false;
        }
    }
    if st.done_flag && done {
        event("finish");
        return false;
    }
    true
}

#[derive(Clone, Copy, Debug)]
pub struct BaseActionInput {
    pub obj: bool,
    pub info_flags: Option<u32>,
    pub actor: bool,
    pub actor_check: bool,
    pub audio: bool,
}

/// 0x006aff40: 対象が無ければ false。問い合わせが失敗したら
/// 親から対象を取り、対象を初期化し資源を取り、対象がありそのチェックが
/// 成立し (情報が無いか flags&2) なら効果を (資源,0,0,0,2.0) で出し、
/// 状態=7、付け替えと後処理2件をして false。
/// 成功したら状態=3、(値,arg,0,1.0,0) でアクションし付け替え (引数1)、
/// 音声保持があれば (0,0.75) で再生して true。
/// 戻り値は (成否, 状態)。問い合わせは値と出力コードを書き換える seam。
pub fn base_action(
    inp: BaseActionInput,
    arg: i32,
    mut query: impl FnMut(&mut f32, &mut i32) -> bool,
    event: &mut dyn FnMut(&str),
) -> (bool, i32) {
    if !inp.obj {
        return (false, 0);
    }
    let mut value = 0.0f32;
    let mut out_code = 0i32;
    if !query(&mut value, &mut out_code) {
        event("init_obj");
        event("get_resource");
        if inp.actor && inp.actor_check && (inp.info_flags.is_none() || (inp.info_flags.unwrap() & 2) != 0) {
            event("effect");
        }
        event("reattach:0");
        event("post_a");
        event("post_b");
        return (false, 7);
    }
    let _ = (value, arg);
    event("action");
    event("reattach:1");
    if inp.audio {
        event("play_audio");
    }
    (true, 3)
}

#[derive(Clone, Debug, Default)]
pub struct MoveLink {
    pub tracker_done: bool,
    pub tracker_cur: i32,
    pub tracker_max: i32,
    pub has_owner: bool,
}

#[derive(Clone, Debug, Default)]
pub struct MoveState {
    pub unk84: f32,
    pub mode: i32,
    pub start_clock: f32,
    pub links: Vec<MoveLink>,
}

#[derive(Clone, Copy, Debug)]
pub struct MoveInput {
    pub dt: f32,
    pub bit5: bool,
    pub ent_pos: (f32, f32, f32),
    pub branch_a: bool,
    pub height_val: f32,
    pub dest_z: f32,
    pub speed80: f32,
    pub data_pos: Option<(f32, f32, f32)>,
    pub proceed: bool,
    pub total_limit: f32,
    pub global_timer: i32,
    pub global_flag: bool,
    pub target_pos: Option<(f32, f32, f32)>,
    pub data_pos2: Option<(f32, f32, f32)>,
    pub tracking: (f32, f32, bool, i32, i32),
    pub scale: f32,
    pub dest_node: bool,
    pub clock: f32,
    pub sound_playing: bool,
}

fn len3(v: (f32, f32, f32)) -> f32 {
    (v.0 * v.0 + v.1 * v.1 + v.2 * v.2).sqrt()
}

/// 0x006abcd0: dt==0 かビット5が立っていれば即 return。位置は実体フィールドの
/// ビットコピー (=同値)。分岐A (保持あり・mode 0): 高さが目的地 z 以上なら
/// 目的地設定、移動 (0, speed*dt, 0) を適用し、移動量の長さを累積して
/// 限度超過で終了イベント、続行不可なら return。
/// 分岐B (mode 1): リンクをたどって各要素を更新し、完了した要素は
/// 所有者から外してリンクを繋ぎ替え破棄する。
/// 大域タイマ<=0 かつ大域フラグが無ければ追跡処理 (対象がある場合と
/// データ位置を使う場合) を行い、開始済みなら mode=2 とフラグ 0x4000 を立てる。
/// 目的地ノードがあれば位置を書き、最後に完了条件か
/// (mode 1 かつ時計差>3.0) で音声停止と終了判定を行う。
pub fn projectile_move(st: &mut MoveState, inp: MoveInput, event: &mut dyn FnMut(&str)) {
    if inp.dt == 0.0 || inp.bit5 {
        return;
    }
    let position = inp.ent_pos;
    if inp.branch_a {
        if inp.height_val >= inp.dest_z {
            event("set_dest");
        }
        event("move_apply");
        let now = inp.data_pos.unwrap_or(position);
        let old = inp.data_pos2.unwrap_or(position);
        let delta = (now.0 - old.0, now.1 - old.1, now.2 - old.2);
        let total = st.unk84 + len3(delta);
        st.unk84 = total;
        if total > inp.total_limit {
            event("finish");
        }
        if !inp.proceed {
            return;
        }
    } else if st.mode == 1 {
        let mut kept: Vec<MoveLink> = Vec::new();
        for link in st.links.drain(..) {
            event("update_link");
            if !link.tracker_done && link.tracker_cur >= link.tracker_max {
                if link.has_owner {
                    event("remove_child");
                }
                event("delete_link");
            } else {
                kept.push(link);
            }
        }
        st.links = kept;
    }
    if inp.global_timer <= 0 && !inp.global_flag {
        let active = st.mode != 0;
        let threshold = inp.tracking.0 * inp.tracking.1;
        if let Some(tp) = inp.target_pos {
            let delta = (tp.0 - position.0, tp.1 - position.1, tp.2 - position.2);
            if !active || inp.scale * inp.speed80 > threshold {
                event("track");
            }
            let vertical = delta.2;
            let flat = len3((delta.0, delta.1, 0.0));
            let _angle = vertical.atan2(flat);
            event("set_rotation");
        } else if let Some(cp) = inp.data_pos {
            let delta = (position.0 - cp.0, position.1 - cp.1, position.2 - cp.2);
            let distance = len3(delta);
            if !active || inp.scale * inp.speed80 > threshold {
                let _ = distance;
                event("track");
            }
            if inp.tracking.2 {
                st.mode = 2;
                event("set_mode2_flags");
            }
        }
    }
    if inp.dest_node {
        event("write_dest");
    }
    let tracker_finished = !inp.tracking.2 && inp.tracking.3 >= inp.tracking.4;
    if tracker_finished || (st.mode == 1 && inp.clock - st.start_clock > 3.0) {
        if inp.sound_playing {
            event("sound_stop");
            event("sound_release");
        }
        if st.links.is_empty() {
            event("finish");
        }
    }
}
