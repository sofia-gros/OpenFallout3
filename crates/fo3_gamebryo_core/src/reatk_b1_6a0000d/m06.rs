//! その6: 効果値・音楽再生・オーラ・武器読込・自己状態読込。

#[derive(Clone, Copy, Debug)]
pub struct EffectActor {
    pub value_id: u32,
    pub amount: f32,
    pub debug: bool,
}

/// 0x006a7620: 参照先の対象から値を取り、値が 0 でなければ
/// (対象, 値, 量, true) で適用し、大域デバッグが有効なら量を倍精度でログする。
pub fn refresh_effect_value(actor: Option<EffectActor>, event: &mut dyn FnMut(&str)) {
    if let Some(a) = actor {
        event("get_value");
        if a.value_id != 0 {
            event("apply");
            if a.debug {
                event("log_value");
            }
        }
    }
}

#[derive(Clone, Debug, Default)]
pub struct MusicState {
    pub ready: bool,
    pub manager_ok: bool,
    pub state: u16,
    pub current_file: String,
    pub volume: f32,
    pub saved_volume: f32,
    pub flags28: u32,
    pub flag269: bool,
    pub field54: u32,
}

#[derive(Clone, Debug, Default)]
pub struct MusicSeams {
    pub cell_name: Option<String>,
    pub name_eq_default: bool,
    pub name_eq_other: bool,
    pub path_eq: bool,
    pub pick_ok: bool,
    pub create_ok: bool,
    pub hr_create: i32,
    pub hr_add_filter: i32,
    pub hr_qi: i32,
    pub hr_render: i32,
    pub fallback_result: bool,
    pub type9_volume: f32,
    pub normal_volume: f32,
}

/// 0x006becf0: 音楽再生の状態機械。準備/管理者フラグが無ければ false。
/// 状態 3 で type3 は不可、状態 9 では type9 のみ可で音量を別経路で決め、
/// 状態 5 で type3/0 は失敗経路へ。それ以外は通常音量。
/// type3 はクリア経路 (停止・ファイル名消去・状態=type・false)。
/// ファイル決定後、同名ガード (type 0xFFFF かつ非 force) を経て、
/// 状態 8 の扱い、状態 5/0 の扱いを順に適用し、パス決定
/// (path 直接 / 0xFFFF の分岐 / same のとき大域名から構築 / 選択関数) を行う。
/// 状態が 9/8 でなく現在名と異なれば false。臨界区間内で旧再生を止め、
/// 新規作成→生成可否→フィルタ生成 (失敗時 0x800401f0 なら初期化して false)→
/// フィルタ追加→インタフェース取得 (同上)→描画、の順に進み、
/// フラグ 0x18 が無ければ音量設定し、現在名をコピーして
/// flags28|=1、状態=type として true を返す。
pub fn music_play(
    st: &mut MusicState,
    ty: u16,
    path: Option<String>,
    force: bool,
    seams: &MusicSeams,
    event: &mut dyn FnMut(&str),
) -> bool {
    if !st.ready || !st.manager_ok {
        return false;
    }
    if ty == 3 && st.state == 3 {
        return false;
    }
    if st.state == 9 {
        if ty != 9 {
            return false;
        }
        st.volume = seams.type9_volume;
        st.saved_volume = st.volume;
    } else {
        if st.state == 5 && (ty == 3 || ty == 0) {
            return false;
        }
        st.volume = seams.normal_volume;
    }
    if ty == 3 {
        event("stop");
        st.current_file.clear();
        st.state = ty;
        return false;
    }
    // ファイル決定
    let mut file: Option<String> = Some(st.current_file.clone());
    let mut chosen_path: Option<String> = path.clone();
    if ty == 9 {
        if chosen_path.is_none() {
            event("stop");
            st.current_file.clear();
            st.state = ty;
            return false;
        }
    } else if ty == 0xFFFF {
        if let Some(name) = &seams.cell_name {
            file = Some(name.clone());
        }
    }
    // 原典の file は現在名バッファへのポインタで常に非 null のため named 経路へ進む。
    let _ = &file;
    // named 経路
    if seams.name_eq_default && ty == 0xFFFF && !force {
        return false;
    }
    let same = st.state == 5 && ty == 6;
    let state = st.state;
    if seams.name_eq_other {
        if state == 8 {
            st.state = ty;
            return false;
        }
    } else if state == 8 {
        if (st.flags28 & 2) == 0 && chosen_path.is_none() {
            chosen_path = Some(st.current_file.clone());
        }
    }
    if state == 5 {
        if ty == 8 {
            st.state = 0;
        }
    } else if state == 0 && ty == 0 && !st.flag269 {
        return false;
    }
    // パス決定
    let buf: String;
    if let Some(p) = &chosen_path {
        buf = p.clone();
    } else if ty == 0xFFFF {
        st.field54 = 0;
        if seams.cell_name.is_some() {
            event("delegate_cell");
            return seams.fallback_result;
        }
        st.state = 0;
        event("stop");
        event("delegate_default");
        return seams.fallback_result;
    } else if same {
        buf = st.current_file.clone();
        event("normalize_buf");
    } else if !seams.pick_ok {
        return false;
    } else {
        buf = format!("music:{}", ty);
    }
    if st.state != 9 && st.state != 8 && !seams.path_eq {
        return false;
    }
    event("enter_critical");
    event("stop");
    event("create_player");
    if !seams.create_ok {
        event("delete_player");
        event("leave_critical");
        return false;
    }
    event("create_filter");
    if seams.hr_create < 0 {
        if seams.hr_create == 0x800401f0u32 as i32 {
            event("co_initialize");
        }
        event("leave_critical");
        return false;
    }
    if seams.hr_add_filter < 0 {
        event("leave_critical");
        return false;
    }
    if seams.hr_qi < 0 {
        if seams.hr_qi == 0x800401f0u32 as i32 {
            event("co_initialize");
        }
        event("leave_critical");
        return false;
    }
    if seams.hr_render < 0 {
        event("leave_critical");
        return false;
    }
    event("query_interfaces");
    if (st.flags28 & 0x18) == 0 {
        event("set_volume");
    }
    st.current_file = buf;
    st.flags28 |= 1;
    st.state = ty;
    event("leave_critical");
    true
}

#[derive(Clone, Copy, Debug)]
pub struct AuraActor {
    pub is_player: bool,
    pub process: bool,
    pub pos: (f32, f32, f32),
    pub status_blocked: bool,
    pub process_state: bool,
    pub flag_bit: bool,
    pub ready: bool,
}

/// 0x006a7220: データと対象があり、対象がプレイヤーでなく処理を持つときだけ判定。
/// 範囲 = c1*c2 を二乗し、プレイヤー位置との差の二乗長より大きければ、
/// 状態系の3条件が全て不成立のときに (remove でなければ効果を生成し、
/// 準備できれば登録して true、できなければ破棄) true を返す。
/// 範囲外で remove なら除去を呼ぶ。最後は false。
pub fn actor_aura_check(
    data_present: bool,
    actor: Option<AuraActor>,
    player_pos: (f32, f32, f32),
    remove: bool,
    consts: (f32, f32),
    event: &mut dyn FnMut(&str),
) -> bool {
    if data_present {
        if let Some(a) = actor {
            if !a.is_player && a.process {
                let mut range = consts.0 * consts.1;
                range *= range;
                let delta = (
                    player_pos.0 - a.pos.0,
                    player_pos.1 - a.pos.1,
                    player_pos.2 - a.pos.2,
                );
                let sq = delta.0 * delta.0 + delta.1 * delta.1 + delta.2 * delta.2;
                if range > sq && !a.status_blocked && !a.process_state && !a.flag_bit {
                    if !remove {
                        event("create_effect");
                        if a.ready {
                            event("register_effect");
                            return true;
                        }
                        event("delete_effect");
                    }
                    return true;
                }
                if remove {
                    event("remove");
                }
            }
        }
    }
    false
}

#[derive(Clone, Debug)]
pub struct WeaponItem {
    pub len_raw: u16,
    pub text: String,
}

#[derive(Clone, Debug)]
pub struct WeaponLoadInput {
    pub b_a4: bool,
    pub actor: Option<u32>,
    pub main_item: Option<Option<WeaponItem>>,
    pub version: u8,
    pub entries: Vec<Option<Option<WeaponItem>>>,
    pub block: bool,
    pub block_check_zero: bool,
    pub form48_cast: bool,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct WeaponLoadOut {
    pub b_a6: bool,
    pub b_a7: bool,
}

/// 0x006a4650: 基底処理の後、保持フラグがあれば主アイテムの武器名
/// (長さ 0xffff は実文字列長) と各装備要素のモデル名を読み込む。
/// 主アイテムと各要素は変換後、版数が 0x61 未満なら複製に差し替えて適用する。
/// 最後に保持フラグがあればブロック判定が 0 のときだけ二重適用する。
/// 注: 原典は主アイテム処理で対象参照を無条件に使うため、アイテムがある場合は
/// 対象参照の存在が前提 (未定義動作は一致対象外として記録)。
pub fn load_weapon_view(inp: WeaponLoadInput, event: &mut dyn FnMut(&str)) -> WeaponLoadOut {
    event("base_load");
    let mut out = WeaponLoadOut::default();
    if inp.b_a4 {
        if let Some(Some(w)) = &inp.main_item {
            let len = if w.len_raw == 0xffff { w.text.len() } else { w.len_raw as usize };
            if len > 0 {
                out.b_a6 = true;
                event("load_weapon_name");
            }
        }
        for e in &inp.entries {
            if let Some(Some(_bm)) = e {
                out.b_a7 = true;
                event("load_biped");
            }
        }
    }
    if inp.main_item.is_some() {
        event("convert_main");
        if inp.version < 0x61 {
            event("replace_main");
        }
        event("apply_main");
    }
    for e in &inp.entries {
        if e.is_some() {
            event("convert_entry");
            if inp.version < 0x61 {
                event("replace_entry");
            }
            event("apply_entry");
        }
    }
    if inp.b_a4 && inp.block {
        if inp.block_check_zero {
            event("apply_block");
            event("apply_block2");
        }
    }
    let _ = inp.form48_cast;
    out
}

#[derive(Clone, Copy, Debug)]
pub struct SelfLoadInput {
    pub a_chain: Option<u32>,
    pub c: u32,
    pub m20: f32,
    pub m24: i8,
    pub retained: bool,
    pub node: bool,
    pub b_valid: bool,
    pub proc_scale: Option<f32>,
    pub read_out: u16,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SelfLoadOut {
    pub m2c: u32,
    pub m20: f32,
    pub m24: i8,
    pub read_out: u16,
}

/// 0x006b3260: 基底読込の後、旧保持値を退避し、新しい保持値を
/// (引数チェーンがあればその先、無ければ第3引数) から取る。
/// 2フィールドを退避してリセットし復元、大域の現在値を旧値へ差し替えて
/// 2バイト読み、保持対象があればノードを引き scale (既定 -1、処理系の
/// scale が取れればそれ) で適用する。大域を復元し旧値を解放、最後に 0 化する。
pub fn load_self_state(inp: SelfLoadInput, event: &mut dyn FnMut(&str)) -> SelfLoadOut {
    event("base_read");
    let m2c = inp.a_chain.unwrap_or(inp.c);
    event("reset_self");
    event("swap_global");
    event("read:2");
    if inp.retained && inp.node {
        let scale = if inp.b_valid { inp.proc_scale.unwrap_or(-1.0) } else { -1.0 };
        let _ = scale;
        event("apply_retained");
    }
    event("restore_global");
    event("free_old");
    event("set_zero");
    SelfLoadOut { m2c, m20: inp.m20, m24: inp.m24, read_out: inp.read_out }
}
