//! 拘束チェーン支援の後半: プロキシ設定複写、相対姿勢適用、キー所有判定、
//! 配列バッファ挿入の下書き。

pub use crate::b030_proxy_chain::Vec4;

/// プロキシ設定の複写元。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProxySetupSource {
    /// 位置ベクトル。
    pub vec_a: Vec4,
    /// 値 1。
    pub v1: f32,
    /// 値 2。
    pub v2: f32,
    /// 値 3。
    pub v3: f32,
    /// 値 4。
    pub v4: f32,
    /// 値 5。
    pub v5: f32,
    /// 参照識別値。
    pub reference: u64,
    /// 値 6。
    pub v6: u64,
    /// 値 7。
    pub v7: u64,
    /// 値 8。
    pub v8: u64,
    /// 値 9。
    pub v9: u64,
    /// 値 10。
    pub v10: u64,
    /// 角度。
    pub angle: f32,
    /// 値 11。
    pub v11: f32,
    /// 値 12。
    pub v12: f32,
    /// 値 13。
    pub v13: f32,
    /// 方向ベクトル。
    pub direction: Vec4,
}

/// プロキシ設定の複写先。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ProxySetupState {
    /// 位置ベクトル。
    pub vec_a: Vec4,
    /// 値 1。
    pub v1: f32,
    /// 値 2。
    pub v2: f32,
    /// 値 3。
    pub v3: f32,
    /// 値 4。
    pub v4: f32,
    /// 値 5。
    pub v5: f32,
    /// 参照識別値。
    pub reference: u64,
    /// 値 6。
    pub v6: u64,
    /// 値 7。
    pub v7: u64,
    /// 値 8。
    pub v8: u64,
    /// 値 9。
    pub v9: u64,
    /// 値 10。
    pub v10: u64,
    /// 角度の余弦。
    pub angle_cos: f32,
    /// 値 11。
    pub v11: f32,
    /// 値 12。
    pub v12: f32,
    /// 値 13。
    pub v13: f32,
    /// 正規化済み方向ベクトル。
    pub direction: Vec4,
    /// ゼロ化されるベクトル。
    pub zeroed: Vec4,
}

/// プロキシ設定を複写する。参照の通知シームを先に呼び、各値を順に写し、
/// 角度は余弦を取り、方向ベクトルは長さで割って正規化する（長さ 0 なら
/// 逆数は 0）。末尾の要素列処理は外部シーム側の責務として分離する。
pub fn copy_proxy_setup(
    state: &mut ProxySetupState,
    src: &ProxySetupSource,
    notify_ref: &mut dyn FnMut(u64),
) {
    notify_ref(src.reference);
    if state.reference != 0 {
        notify_ref(state.reference);
    }
    state.vec_a = src.vec_a;
    state.v1 = src.v1;
    state.v2 = src.v2;
    state.v3 = src.v3;
    state.v4 = src.v4;
    state.v5 = src.v5;
    state.reference = src.reference;
    state.v6 = src.v6;
    state.v7 = src.v7;
    state.v8 = src.v8;
    state.v9 = src.v9;
    state.v10 = src.v10;
    state.angle_cos = src.angle.cos();
    state.v11 = src.v11;
    state.v12 = src.v12;
    state.v13 = src.v13;
    state.direction = src.direction;
    let l = state.direction[0] * state.direction[0]
        + state.direction[1] * state.direction[1]
        + state.direction[2] * state.direction[2];
    let inv = if l != 0.0 { 1.0 / l.sqrt() } else { 0.0 };
    for c in state.direction.iter_mut() {
        *c *= inv;
    }
    state.zeroed = [0.0; 4];
}

/// 相対姿勢適用のシーム群。
pub trait RelativeOrientationSink {
    /// 変換済み点を 2 点分受けて積む。
    fn push_pair(&mut self, first: Vec4, second: Vec4, a4: i32, a5: i32, a6: i32);
    /// 参照対象として第 2 オブジェクトを登録する。
    fn add_referenced(&mut self, other: u64);
}

/// レコード選択の写し。種別バイトが 1 のレコードだけが実体を持ち、
/// それ以外は無効として扱う。
pub fn select_record(kind_byte: u8, present: bool) -> bool {
    present && kind_byte == 1
}

/// 相対姿勢を適用する。両オブジェクトの変換点を求めて sink へ積み、
/// 最後に第 2 オブジェクトを参照登録する順序を再現する。
pub fn apply_relative_orientation(
    sink: &mut dyn RelativeOrientationSink,
    first_point: Vec4,
    second_point: Vec4,
    other: u64,
    a4: i32,
    a5: i32,
    a6: i32,
) {
    sink.push_pair(first_point, second_point, a4, a5, a6);
    sink.add_referenced(other);
}

/// キー所有判定の分岐結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeyOwnerOutcome {
    /// 範囲取得に失敗し 1 を返す。
    RangeFailed,
    /// 末尾一致で解決し 0 を返す。
    ResolvedLast,
    /// 先頭一致で解決し 0 を返す。
    ResolvedFirst,
    /// どちらにも一致せず 1 を返す。
    Unresolved,
}

/// キー所有判定の中核分岐。範囲取得が失敗すれば即 1。リストが空なら
/// 第 1 キーを追加してから末尾照合へ進む原典順序のうち、照合分岐のみを
/// ここに写し、リスト操作は呼び出し側シームが担う。
pub fn key_owner_outcome(
    range_ok: bool,
    last: Option<u64>,
    first: Option<u64>,
    key_a: u64,
    key_b: u64,
) -> KeyOwnerOutcome {
    if !range_ok {
        return KeyOwnerOutcome::RangeFailed;
    }
    if last == Some(key_a) || last == Some(key_b) {
        return KeyOwnerOutcome::ResolvedLast;
    }
    if first == Some(key_a) || first == Some(key_b) {
        return KeyOwnerOutcome::ResolvedFirst;
    }
    KeyOwnerOutcome::Unresolved
}

