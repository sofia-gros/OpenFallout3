//! 50–99行帯その7: サウンド・モデル・物理リスナー。

/// 0x006bdab0 / 0x006bd9c0 共通の再生フラグ計算。
/// data フラグ bit0x40 なら (f&~2)|1、そうでなく (f&3)==0 なら (f&~1)|2。
/// bit0 で |0x40、bit0x800 で |0x8000000、最後に変換値 extra を OR する。
pub fn sound_playback_flags(flags: u32, data_flags: u32, extra: u32) -> u32 {
    let mut f = flags;
    if data_flags & 0x40 != 0 {
        f = (f & !2) | 1;
    } else if f & 3 == 0 {
        f = (f & !1) | 2;
    }
    if data_flags & 1 != 0 {
        f |= 0x40;
    }
    if data_flags & 0x800 != 0 {
        f |= 0x8000000;
    }
    f | extra
}

/// 0x006bdab0: name が無ければ false。名前でサウンドを引き、当たって
/// path があればパスを写しフラグを計算して form を設定し true。
/// 当たらなければ、ロード中でなくハンドラがあれば警告して false。
pub fn lookup_sound_by_name(
    has_name: bool, has_sound: bool, has_path: bool, is_loading: bool,
    has_handler: bool, mut ev: impl FnMut(&str),
) -> bool {
    if !has_name {
        return false;
    }
    if has_sound && has_path {
        ev("copy");
        ev("form");
        return true;
    }
    if has_handler && !is_loading {
        ev("warn");
    }
    false
}

/// 0x006bd9c0: ID でサウンドを引き、当たって path があればパスを写し
/// フラグを計算して form を設定し true。そうでなければ false。
pub fn lookup_sound_by_id(has_sound: bool, has_path: bool, mut ev: impl FnMut(&str)) -> bool {
    if has_sound && has_path {
        ev("copy");
        ev("form");
        return true;
    }
    false
}

/// 0x006bdbd0: 入力が現在のものと異なる場合だけ切り替える。
/// 再生中なら停止と解放、そうでなければフェードアウトする。
/// data があれば新規作成しフェードインする。最後に値を設定し現在入力を更新する。
/// フェード時間の大域定数は未同定のためイベント名のみで表す。
pub fn switch_sound_input(
    current: &mut i32, input: i32, playing: bool, has_data: bool, value: u32,
    mut ev: impl FnMut(&str),
) {
    if *current != input {
        if playing {
            ev("stop");
            ev("release");
        } else {
            ev("fadeout");
        }
        if has_data {
            ev("create");
            ev("fadein");
        }
        ev(&format!("set:{}", value));
        *current = input;
    }
}

/// 0x006b4110: path が空でなければモデルを読み、複製し、フラグを落として
/// スケール・回転・位置を設定し後処理を呼ぶ。成功すれば true。
pub fn load_model_object(
    path: Option<&str>, has_model: bool, has_clone: bool, mut ev: impl FnMut(&str),
) -> bool {
    if let Some(p) = path {
        if !p.is_empty() && has_model {
            ev("load");
            if has_clone {
                ev("clone");
                ev("flags");
                ev("post");
                return true;
            }
        }
    }
    false
}

/// 0x006a0ce0: 参照・対象・出力・対象者のいずれかが無い、または無効フラグが
/// 立っていれば戻る。出力位置へ参照位置を写し、水平距離と pitch/heading を
/// 計算して回転を設定し、対象者を (dt, 水平距離, 設定値, false) で呼ぶ。
pub fn aim_controller(
    guards_ok: bool, ref_pos: [f32; 3], target_pos: [f32; 3], dt: f32, setting: f32,
    mut ev: impl FnMut(&str),
) -> bool {
    if !guards_ok {
        return false;
    }
    let flat_x = target_pos[0] - ref_pos[0];
    let flat_y = target_pos[1] - ref_pos[1];
    let horizontal = (flat_x * flat_x + flat_y * flat_y).sqrt();
    let dz = target_pos[2] - ref_pos[2];
    let pitch = dz.atan2(horizontal);
    let heading = flat_x.atan2(flat_y);
    ev(&format!("rot:{}:{}", heading, pitch));
    ev(&format!("call:{}:{}:{}", dt, horizontal, setting));
    true
}

/// 0x006ad2b0: 方向 = アクタ位置*定数 - point。強さ（seam で解決）が 0 以下なら戻る。
/// 上限でクランプし倍率を掛ける。方向の z に 0.5 を足して力を作り、
/// 衝撃 = 力*定数 とし、2回起こして衝撃を適用する。
/// 定数群は未同定の大域値のため引数 seam で受ける。
#[allow(clippy::too_many_arguments)]
pub fn apply_blast(
    pos: [f32; 3], point: [f32; 3], pos_scale: f32, strength_in: f32, cap: f32,
    mult: f32, impulse_const: f32, mut ev: impl FnMut(&str),
) {
    let mut dir = [
        pos[0] * pos_scale - point[0],
        pos[1] * pos_scale - point[1],
        pos[2] * pos_scale - point[2],
    ];
    let mut strength = strength_in;
    if !(strength > 0.0) {
        return;
    }
    if strength > cap {
        strength = cap;
    }
    strength *= mult;
    dir[2] += 0.5;
    let force = [dir[0] * strength, dir[1] * strength, dir[2] * strength];
    let impulse = [
        force[0] * impulse_const,
        force[1] * impulse_const,
        force[2] * impulse_const,
    ];
    ev("wake");
    ev("wake");
    ev(&format!("impulse:{}:{}:{}", impulse[0], impulse[1], impulse[2]));
}

/// 0x006a3110 の接触点。
#[derive(Clone, Copy)]
pub struct Contact {
    pub has_owner: bool,
    pub layer: i32,
    pub reference_is_player: bool,
}

/// 0x006a3110: 接触点を順に処理する。owner が無くレイヤーが 0x1e でなければ
/// 速度と位置を設定する。owner があり参照がプレイヤーのものと一致すれば
/// 設定して走査を打ち切る。
pub fn contact_response(contacts: &[Contact], mut ev: impl FnMut(&str)) {
    for (i, point) in contacts.iter().enumerate() {
        if !point.has_owner {
            if point.layer != 0x1e {
                ev(&format!("set:{}", i));
            }
        } else if point.reference_is_player {
            ev(&format!("set:{}", i));
            break;
        }
    }
}

/// 0x006a3650: フィールドを順に初期化（unk14=0、unk0C=first、unk10=entity、
/// unk14=third、unk18=false）し、entity とその world があれば
/// 衝突・entity・有効化の3種のリスナーを順に登録する。
pub fn construct_listener(
    _first: i32, has_entity: bool, has_world: bool, _third: i32,
    mut ev: impl FnMut(&str),
) {
    if has_entity && has_world {
        ev("reg:collision");
    }
    if has_entity && has_world {
        ev("reg:entity");
    }
    if has_entity && has_world {
        ev("reg:activation");
    }
}

/// 0x006b8e40: 対象を変換できなければ戻る。親参照（原典は複数回取得する）を
/// 取得できなければ戻る。count が 0 でなく、変換した level が
/// 変換した required 以上なら解除する。変換は seam。
pub fn open_effect_check(
    cast_ok: bool, parents: &[bool], count: i32, magnitude: f32, required_raw: i32,
    conv: impl Fn(i32) -> i32, mut ev: impl FnMut(&str),
) {
    if !cast_ok {
        return;
    }
    let mut calls = parents.iter();
    if !calls.next().copied().unwrap_or(false) {
        return;
    }
    let _count_parent = calls.next().copied().unwrap_or(false);
    let level = conv(magnitude as i32);
    let _req_parent = calls.next().copied().unwrap_or(false);
    let required = conv(required_raw);
    if count != 0 && level >= required {
        ev("unlock");
    }
}

/// 0x006a8bf0 の結果。
#[derive(Debug, PartialEq)]
pub enum LockOutcome {
    None,
    Reset,
    Created(u8),
}

/// 0x006a8bf0: 対象を変換できなければ何もしない。親参照が無ければ何もしない。
/// 既存ロックがあり (flags&2)==0 または flags&1 が立てば解除(false) して戻る。
/// そうでなければ新規ロック（level=(u8)magnitude, key=0, flags=2）を作り
/// 2回の通知を行う。
pub fn lock_effect_check(
    cast_ok: bool, lock_flags: Option<i32>, magnitude: f32, mut ev: impl FnMut(&str),
) -> LockOutcome {
    if !cast_ok {
        return LockOutcome::None;
    }
    if let Some(flags) = lock_flags {
        if flags & 2 == 0 || flags & 1 != 0 {
            ev("off");
            return LockOutcome::Reset;
        }
    }
    let level = magnitude as u8;
    ev(&format!("create:{}", level));
    ev("notify:a");
    ev("notify:b");
    LockOutcome::Created(level)
}
