//! VV-103 下書き: FaceGen キーフレーム・アニメーション状態群。
//!
//! 根拠: 正典 staging ファイル `src/f3staging/f3blk_00580000_o2.cpp` の
//! 各関数本体トレース。キーフレーム実体 (構築・破棄・リスト登録) は
//! 名前つきシームとして分離し、本体側の条件順序と呼出順序を再現する。

/// キーフレームのシーム: 種別・時刻・値列と登録先への適用。
pub trait KeyframeSeam {
    /// 時刻/重みを設定する (原典の bool 戻りは本体では使わない)
    fn set_time(&mut self, time: f32);
    /// 値が違うときだけ書く (index が範囲外なら何もしない)
    fn set_value(&mut self, index: u32, value: f32);
    /// リストへ登録する (対象リストの識別子は呼び出し側が持つ)
    fn apply_to(&mut self, list_id: u32);
}

/// 原典 0x00586520: 音素キーフレーム (種別 PHONEME=0、16 要素) の適用。
/// 構築は検証より先。dead・values 無し・time<0 で即戻る。
/// 16 要素すべてが 0..=1 の範囲内であることを確認してから
/// 時刻設定 → 16 要素の設定 → リスト (所有者 +0xbc) への登録を行う。
/// 範囲外があれば時刻設定すら行わない。
pub fn apply_phoneme_frame(
    frame: &mut dyn KeyframeSeam,
    dead: bool,
    values: Option<&[f32; 16]>,
    time: f32,
) {
    if dead {
        return;
    }
    let values = match values {
        None => return,
        Some(v) => v,
    };
    if time < 0.0 {
        return;
    }
    for i in 0..16 {
        if values[i] < 0.0 || values[i] > 1.0 {
            return;
        }
    }
    frame.set_time(time);
    for i in 0..16 {
        frame.set_value(i as u32, values[i]);
    }
    frame.apply_to(0xbc);
}

/// 原典 0x00586720: 変形キーフレーム (種別 2、17 要素) の適用。
/// 構築は常に行う。disabled でなく src があり、かつ
/// `!(weight < 0.0)` (NaN は通る) のときだけ、重み設定 →
/// 17 要素の設定 → リスト (所有者 +0x88) への登録を行う。
pub fn apply_modifier_frame(
    frame: &mut dyn KeyframeSeam,
    disabled: bool,
    src: Option<&[f32; 17]>,
    weight: f32,
) {
    if !disabled {
        if let Some(src) = src {
            if !(weight < 0.0) {
                frame.set_time(weight);
                for i in 0..17 {
                    frame.set_value(i as u32, src[i]);
                }
                frame.apply_to(0x88);
            }
        }
    }
}

/// 原典 0x00586b20: 種別で分岐するキーフレーム適用。
/// dead なら何もしない。PHONEME(0): 16 要素で +0xbc リスト、
/// MODIFIER(2): 17 要素で +0x88 リスト、CUSTOM(3): 1 要素で +0xf0 リスト。
/// EXPRESSION(1) を含む他の種別では何もしない (switch に case が無い)。
/// 各 case とも構築 → 時刻設定 → 登録の順で、値の設定は行わない。
pub fn apply_typed_frame(
    make_frame: &mut dyn FnMut(u32, u32) -> Box<dyn KeyframeSeam>,
    dead: bool,
    morph_type: i32,
    time: f32,
) {
    if dead {
        return;
    }
    match morph_type {
        0 => {
            let mut frame = make_frame(0, 16);
            frame.set_time(time);
            frame.apply_to(0xbc);
        }
        2 => {
            let mut frame = make_frame(2, 17);
            frame.set_time(time);
            frame.apply_to(0x88);
        }
        3 => {
            let mut frame = make_frame(3, 1);
            frame.set_time(time);
            frame.apply_to(0xf0);
        }
        _ => {}
    }
}

/// 原典 0x0058a730: フレームリストへの複製追加の可否と追加。
/// list 無し → false。自分の時刻が負 → false。
/// list が空でなければ末尾要素を取り、末尾が無い/無効 → false、
/// 種別が自分と違う → false。全て通れば複製を末尾へ追加し true。
/// 複製と追加はシーム (append_copy) が行う。
pub struct FrameAppendState {
    /// 自分の時刻
    pub own_time: f32,
    /// 自分の種別
    pub own_type: i32,
    /// リストの要素数
    pub list_count: u32,
    /// 末尾要素が存在するか
    pub has_tail: bool,
    /// 末尾要素が有効か
    pub tail_valid: bool,
    /// 末尾要素の種別
    pub tail_type: i32,
}

/// 原典 0x0058a730 本体 (上記コメント参照)。
pub fn append_frame_if_valid(
    state: &FrameAppendState,
    has_list: bool,
    append_copy: &mut dyn FnMut(),
) -> bool {
    if !has_list {
        return false;
    }
    if state.own_time < 0.0 {
        return false;
    }
    if state.list_count != 0 {
        if !state.has_tail || !state.tail_valid {
            return false;
        }
        if state.tail_type != state.own_type {
            return false;
        }
    }
    append_copy();
    true
}

/// 原典 0x00589c20 の対象: 仮想経由で値を持つオブジェクト。
pub trait ValueResetTarget {
    /// 現在値を取得する (仮想スロット 3)
    fn get_value(&mut self) -> f32;
    /// 値を設定する (仮想スロット 4)
    fn set_value(&mut self, value: f32);
    /// index の要素をリセットし変化を返す (仮想スロット 19)
    fn reset_at(&mut self, index: u32) -> bool;
    /// 要素数を保ったままリサイズする (仮想スロット 20)
    fn resize_keep(&mut self, count: u32, arg: i32);
    /// 要素数
    fn count(&self) -> u32;
}

/// 原典 0x00589c20: 全リセット。現在値が 0 でなければ changed=true にし、
/// 値を 0 に設定する。要素を先頭からリセットし、最初に変化した時点で
/// 走査を打ち切る (break)。最後に resize(count, arg) を呼び、
/// changed を返す。
pub fn reset_all_values(target: &mut dyn ValueResetTarget, arg: i32) -> bool {
    let mut changed = false;
    if target.get_value() != 0.0 {
        changed = true;
    }
    target.set_value(0.0);
    let count = target.count();
    for i in 0..count {
        if target.reset_at(i) {
            changed = true;
            break;
        }
    }
    target.resize_keep(count, arg);
    changed
}

/// 原典 0x0058a0c0: バッファの再確保と初期化。
/// size が現在数と違えば、既存バッファを解放し (有無はシーム側)、
/// 数を更新し、size>0 なら新規確保して初期化関数で埋める。
/// その後 (同 size の場合も含め) 数が 0 より大きければ再度
/// 初期化関数で埋める。初期化は「0 埋め / 最大値埋め」の既存下書き
/// (0x0058a990 相当) を使う。
pub fn resize_and_fill_buffer(
    buffer: &mut Vec<f32>,
    size: u32,
    zero: bool,
    fill: &mut dyn FnMut(&mut [f32], bool),
) {
    if size != buffer.len() as u32 {
        buffer.clear();
        if size > 0 {
            buffer.resize(size as usize, 0.0);
            fill(buffer, zero);
        }
    }
    if !buffer.is_empty() {
        fill(buffer, zero);
    }
}

/// 原典 0x0058a6a0: 自分自身の複製を新規確保して返す。
/// 複製の実体化はシーム (clone_self) が行い、本体はそれをそのまま返す。
pub fn clone_frame<T>(clone_self: &mut dyn FnMut() -> T) -> T {
    clone_self()
}

/// 原典 0x00589700 の構築子: 参照オブジェクトを受け取り、
/// その第1・第2要素を取り出す。オブジェクトが無ければ両方とも無し。
/// ベース構築 (数 0 化と全体カウンタ増加) はシーム側の責務。
pub struct HolderParts<T> {
    /// 保持するオブジェクトの識別子
    pub object: Option<u32>,
    /// 第1要素
    pub first: Option<T>,
    /// 第2要素
    pub second: Option<T>,
}

/// 原典 0x00589700 本体 (上記コメント参照)。
/// 代入 (参照数の増減) はシーム側で行い、ここでは取り出し順序
/// (first → second) と無い場合の両方なし化を再現する。
pub fn construct_holder<T: Copy>(
    object: Option<u32>,
    first_of: &mut dyn FnMut(u32) -> T,
    second_of: &mut dyn FnMut(u32) -> T,
) -> HolderParts<T> {
    let mut parts = HolderParts { object, first: None, second: None };
    if let Some(id) = object {
        parts.first = Some(first_of(id));
        parts.second = Some(second_of(id));
    } else {
        parts.second = None;
        parts.first = None;
    }
    parts
}

/// 原典 0x00587a50 の対象: ロック付きの移動体。
pub struct StickMover {
    /// 現在位置 x
    pub x: f32,
    /// 現在位置 y
    pub y: f32,
    /// 目標 x
    pub goal_x: f32,
    /// 目標 y
    pub goal_y: f32,
    /// 無効化フラグ
    pub disabled: bool,
    /// 移動速度の設定値 (float グローバル)
    pub speed: f32,
}

/// 原典 0x00587a50: スティック移動の1ステップ。
/// ロック取得 (シーム側) の後、無効でなければ active=true とし、
/// 最良 index を取得 (シーム)、index<15 なら目標を補正 (シーム) する。
/// dx = goal.x - x、dy = goal.y - y をそれぞれ
/// s = speed * dt で [-s, s] にクランプ (上限を先に判定する形) し、
/// 位置へ加えてから設定関数 (シーム) へ渡す。ロック解放後に active を返す。
pub fn step_stick_movement(
    mover: &mut StickMover,
    dt: f32,
    best_index: &mut dyn FnMut() -> i32,
    adjust_goal: &mut dyn FnMut(i32, &mut f32, &mut f32, f32),
    apply_position: &mut dyn FnMut(f32, f32),
) -> bool {
    let mut active = !mover.disabled;
    if active {
        active = true;
        let index = best_index();
        let mut gx = mover.goal_x;
        let mut gy = mover.goal_y;
        if index < 15 {
            adjust_goal(index, &mut gx, &mut gy, dt);
        }
        let mut dx = gx - mover.x;
        let mut dy = gy - mover.y;
        let s = mover.speed * dt;
        if dx > s {
            dx = s;
        } else if dx < -s {
            dx = -s;
        }
        if dy > s {
            dy = s;
        } else if dy < -s {
            dy = -s;
        }
        mover.x += dx;
        mover.y += dy;
        apply_position(mover.x, mover.y);
    }
    active
}
