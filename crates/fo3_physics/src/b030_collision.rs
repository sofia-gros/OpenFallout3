//! 衝突オブジェクト群の状態判定・モーション種別変更・ビューア文字列収集の下書き。
//!
//! 各関数は台帳トレースの計算順序（条件評価、早期リターン、代入、呼出し順）を
//! そのまま写したもので、外部オブジェクトへの呼出しは名前つきシーム
//! （トレイト）として明示する。

/// 衝突状態を持つノードの最小モデル。状態バイト列への参照を保持する。
pub struct CollisionNode<'a> {
    /// 状態バイト列。無い場合は種別 6 とみなす。
    pub status: Option<&'a [u8]>,
}

/// ノードが存在し、その種別が 6 または 7 であれば真を返す。
/// ノードが無い場合は偽。状態バイト列が無い場合の種別は 6。
pub fn collision_state_is_static_or_keyframed(node: Option<&CollisionNode>) -> bool {
    match node {
        Some(n) => {
            let kind = match n.status {
                Some(s) => s[0xD8],
                None => 6,
            };
            kind == 6 || kind == 7
        }
        None => false,
    }
}

/// メモリコンテキストのスコープ切り替えシーム。
pub trait MemoryContextScope {
    /// 現在のコンテキスト値を返し、引数の値へ差し替える。
    fn swap_context(&mut self, value: u32) -> u32;
}

/// 生成されるノードへの初期化シーム。
pub trait NodeFactory {
    /// ノードを生成し、初期化関数とパラメータ適用関数を順に呼ぶ。
    fn create_and_init(&mut self, param: u32) -> u32;
}

/// スコープ付きでメモリコンテキストを 0x10 に切り替え、ノードを生成して返す。
/// スコープ終了時に元のコンテキスト値へ戻す。
pub fn create_collision_node_scoped<S: MemoryContextScope, F: NodeFactory>(
    scope: &mut S,
    factory: &mut F,
    param: u32,
) -> u32 {
    let old = scope.swap_context(0x10);
    let obj = factory.create_and_init(param);
    let _ = scope.swap_context(old);
    obj
}

/// 剛体の姿勢取得シーム。
pub trait BodyPoseSource {
    /// 回転（四元数 4 成分）を取得する。
    fn get_rotation(&self, out: &mut [f32; 4]);
    /// 平行移動（4 成分）を取得する。
    fn get_translation(&self, out: &mut [f32; 4]);
}

/// 姿勢の受け渡し先シーム。
pub trait PoseSink {
    /// 変換済み姿勢を受け取る。
    fn apply_pose(&mut self, orientation: [f32; 4], translation: [f32; 4]);
}

/// 剛体とその所有ノードのモデル。
pub struct CollBody<'a, B: BodyPoseSource> {
    /// 剛体本体。
    pub body: &'a B,
    /// ノード種別。無い場合は同期しない。
    pub node_kind: Option<u8>,
    /// ノード側の補助オブジェクト有無。
    pub node_has_aux: bool,
    /// 自身側の補助オブジェクトへの通知シーム呼出し回数記録用フラグ。
    pub self_aux_present: bool,
}

/// 剛体の姿勢を所有オブジェクトへ同期する。
/// 剛体が無い、またはノードが無い場合は何もしない。ノード種別が 7 で
/// 補助オブジェクトがある場合は補助通知のみを行い、姿勢同期はしない。
pub fn sync_collision_pose<B: BodyPoseSource>(
    body: Option<&CollBody<B>>,
    notify_aux: &mut dyn FnMut(),
    sink: &mut dyn PoseSink,
) {
    let b = match body {
        Some(v) => v,
        None => return,
    };
    let kind = match b.node_kind {
        Some(k) => k,
        None => return,
    };
    if kind == 7 && b.node_has_aux {
        if b.self_aux_present {
            notify_aux();
        }
        return;
    }
    let mut q = [0.0f32; 4];
    b.body.get_rotation(&mut q);
    // 四元数から姿勢行列成分への変換は所有側の変換シームに委ね、ここでは
    // 取得した回転をそのまま姿勢として渡す順序のみを再現する。
    let orientation = q;
    let mut t = [0.0f32; 4];
    b.body.get_translation(&mut t);
    sink.apply_pose(orientation, t);
}

/// 固定モーション種別かどうか。6 未満、または 8 のとき真。
pub fn is_fixed_motion(kind: i32) -> bool {
    kind < 6 || kind == 8
}

/// モーション種別がキュー投入対象かどうかを判定するシーム側の写し。
pub fn is_motion_type_queued(kind: i32) -> bool {
    kind == 4 || kind == 5
}

/// モーション変更対象の剛体シーム。
pub trait MotionBody {
    /// 現在の種別バイト。対象が無い場合は None。
    fn current_kind(&self) -> Option<i32>;
    /// 種別を設定し、成否を返す。
    fn set_motion(&mut self, kind: i32) -> bool;
    /// 剛体の種別値を取得する。
    fn body_type(&self) -> i32;
    /// 状態を再読込みする。
    fn refresh(&mut self);
}

/// ワールド側の更新シーム。
pub trait WorldUpdater {
    /// ワールドを更新する。
    fn update(&mut self);
}

/// ロックのシーム。取得と、残数 0 での所有者クリアを表す。
pub trait MotionLock {
    /// ロックを取得する。
    fn lock(&mut self);
    /// 残数を 1 減らし、0 になったら所有者をクリアして真を返す。
    fn unlock_step(&mut self) -> bool;
}

/// モーション種別変更の結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MotionChangeOutcome {
    /// 対象が無効で何もしなかった。
    InvalidTarget,
    /// 既に同じ種別だった。
    AlreadySame,
    /// 種別 1 への変更が固定モーションのため拒否された。
    RejectedFixedToDynamic,
    /// 設定に失敗した。
    SetFailed,
    /// 変更が適用された。
    Applied,
}

/// モーション種別を変更する中核処理。
/// 対象の種別確認、種別 1 の固定モーション拒否、ロック下での設定、
/// フラグ bit3 の追従、更新要求時の再読込みとワールド更新の順序を再現する。
#[allow(clippy::too_many_arguments)]
pub fn change_motion_type<B: MotionBody>(
    target_valid: bool,
    body: Option<&mut B>,
    new_type: i32,
    update: bool,
    lock: &mut dyn MotionLock,
    world: Option<&mut dyn WorldUpdater>,
    flags: &mut u32,
) -> MotionChangeOutcome {
    if !target_valid {
        return MotionChangeOutcome::InvalidTarget;
    }
    let rb = match body {
        Some(v) => v,
        None => return MotionChangeOutcome::InvalidTarget,
    };
    let cur = rb.current_kind().unwrap_or(7);
    if cur == new_type {
        return MotionChangeOutcome::AlreadySame;
    }
    if new_type == 1 && is_fixed_motion(cur) {
        return MotionChangeOutcome::RejectedFixedToDynamic;
    }
    lock.lock();
    let ok = rb.set_motion(new_type);
    let _ = lock.unlock_step();
    if !ok {
        return MotionChangeOutcome::SetFailed;
    }
    if is_fixed_motion(rb.current_kind().unwrap_or(7)) {
        *flags |= 8;
    } else {
        *flags &= !8;
    }
    if update {
        let t = rb.body_type();
        if is_motion_type_queued(t) {
            if let Some(w) = world {
                rb.refresh();
                w.update();
                rb.refresh();
            }
        }
    }
    MotionChangeOutcome::Applied
}

/// ビューア表示に使う使用中フラグ。bit5 が立ち、bit6 が落ちているとき真。
pub fn get_use_vel(flags: u16) -> bool {
    (flags & 0x20) != 0 && ((flags >> 6) & 1) == 0
}

/// ビューア文字列の収集先シーム。
pub trait ViewerStrings {
    /// 親側の文字列収集を行う。
    fn collect_parent(&mut self);
    /// 文字列を 1 件追加する。
    fn add(&mut self, text: &str);
}

/// 衝突オブジェクトのビューア文字列を収集する。
/// 親収集、種別名、使用中フラグ表示の順に追加する。
pub fn collect_collision_viewer_strings(
    sink: &mut dyn ViewerStrings,
    type_name: &str,
    flags: u16,
) {
    sink.collect_parent();
    sink.add(type_name);
    let label = if get_use_vel(flags) {
        "bUseVel: true"
    } else {
        "bUseVel: false"
    };
    sink.add(label);
}

/// 既定コンストラクタ相当の生成シーム。
pub trait DefaultNodeAlloc {
    /// 既定状態のノードを生成して識別値を返す。
    fn alloc_default(&mut self) -> u32;
}

/// 既定の衝突ノードを生成する。
pub fn create_default_collision_node(a: &mut dyn DefaultNodeAlloc) -> u32 {
    a.alloc_default()
}

/// フラグ群の下位ビット更新シーム対象の状態。
pub struct FlaggedTarget {
    /// 対象フラグ。
    pub flags: u32,
    /// 補助オブジェクト有無。
    pub has_aux: bool,
}

/// フラグの bit6 が立っている場合に補助オブジェクトの末尾処理を呼び、
/// 立っていない場合は状態更新を行う分岐。
pub fn dispatch_flagged_state(
    target: Option<&FlaggedTarget>,
    param: i32,
    tail: &mut dyn FnMut(),
    update_state: &mut dyn FnMut(i32),
) {
    if let Some(t) = target {
        let shifted = t.flags >> 6;
        if (shifted as u8 & 1) != 0 {
            if t.has_aux {
                tail();
            }
            return;
        }
    }
    update_state(param);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kind_check_matches_trace() {
        let bytes = [0u8; 0x100];
        let mut b = bytes;
        b[0xD8] = 7;
        let n = CollisionNode { status: Some(&b) };
        assert!(collision_state_is_static_or_keyframed(Some(&n)));
        b[0xD8] = 5;
        let n2 = CollisionNode { status: Some(&b) };
        assert!(!collision_state_is_static_or_keyframed(Some(&n2)));
        let n3 = CollisionNode { status: None };
        assert!(collision_state_is_static_or_keyframed(Some(&n3)));
        assert!(!collision_state_is_static_or_keyframed(None));
    }

    #[test]
    fn fixed_motion_and_use_vel() {
        assert!(is_fixed_motion(5));
        assert!(is_fixed_motion(8));
        assert!(!is_fixed_motion(6));
        assert!(!is_fixed_motion(7));
        assert!(get_use_vel(0x20));
        assert!(!get_use_vel(0x60));
        assert!(!get_use_vel(0x00));
    }
}
