//! 3 次元位置補間器の下書き。
//!
//! 位置データ（キー列）を持つ補間器について、データ内部フィールドの取得、
//! 無効位置との比較、値の保持・解放、ストリーム読み書き、定数キー列の畳み込み、
//! 範囲補間器の生成、時刻更新、複製、破棄、フィールド一覧への追加を行う。

use std::cell::RefCell;
use std::rc::Rc;

/// 無効位置を表す番兵値（3 成分とも最大有限値の負数）。
pub const INVALID_POINT: [f32; 3] = [-f32::MAX, -f32::MAX, -f32::MAX];

/// 参照カウント付きオブジェクトの記録。
#[derive(Debug, Default)]
pub struct RefObj {
    /// 現在の参照数。
    pub ref_count: i32,
    /// 参照を増やした回数。
    pub inc_calls: u32,
    /// 参照を減らした回数。
    pub dec_calls: u32,
    /// 参照数が 0 になり削除されたかどうか。
    pub deleted: bool,
}

impl RefObj {
    /// 参照数を 1 増やす。
    pub fn inc_ref(&mut self) {
        self.ref_count += 1;
        self.inc_calls += 1;
    }
    /// 参照数を 1 減らし、0 になったら削除済みにする。0 になったら true。
    pub fn dec_ref(&mut self) -> bool {
        self.ref_count -= 1;
        self.dec_calls += 1;
        if self.ref_count == 0 {
            self.deleted = true;
            return true;
        }
        false
    }
}

/// 共有される参照カウント付きオブジェクト。
pub type SharedRef = Rc<RefCell<RefObj>>;

/// 参照カウント付きオブジェクトを新規作成する。
pub fn new_shared_ref(initial: i32) -> SharedRef {
    Rc::new(RefCell::new(RefObj { ref_count: initial, ..Default::default() }))
}

/// 位置データの内部フィールド群（オフセット位置にある値）。
#[derive(Debug, Clone, Copy, Default)]
pub struct PosDataFields {
    /// オフセット 0x08 のポインタ値。
    pub field_at_08: usize,
    /// オフセット 0x0c のポインタ値。
    pub field_at_0c: usize,
    /// オフセット 0x10 のポインタ値。
    pub field_at_10: usize,
    /// オフセット 0x14 のバイト値。
    pub byte_at_14: u8,
}

/// データが無ければ 0、あればオフセット 0x08 の値を返す。
pub fn data_field_at_08(data: Option<&PosDataFields>) -> usize {
    match data {
        None => 0,
        Some(d) => d.field_at_08,
    }
}

/// データが無ければ 0、あればオフセット 0x10 の値を返す。
pub fn data_field_at_10(data: Option<&PosDataFields>) -> usize {
    match data {
        None => 0,
        Some(d) => d.field_at_10,
    }
}

/// データが無ければ 0、あればオフセット 0x0c の値を返す。
pub fn data_field_at_0c(data: Option<&PosDataFields>) -> usize {
    match data {
        None => 0,
        Some(d) => d.field_at_0c,
    }
}

/// データが無ければ 0、あればオフセット 0x14 のバイトを返す。
pub fn data_byte_at_14(data: Option<&PosDataFields>) -> u8 {
    match data {
        None => 0,
        Some(d) => d.byte_at_14,
    }
}

/// 位置データを持つ場合は常に false、無い場合は現在値が無効位置と
/// 1 成分でも異なれば true、すべて一致すれば false を返す。
pub fn pose_differs_from_invalid(has_pos_data: bool, value: [f32; 3]) -> bool {
    if has_pos_data {
        return false;
    }
    if value[0] != INVALID_POINT[0] || value[1] != INVALID_POINT[1] || value[2] != INVALID_POINT[2] {
        return true;
    }
    false
}

/// 参照を保持しながら 3 成分値を差し替えるホルダ。
#[derive(Debug, Default)]
pub struct ValueHolder {
    /// 保持中の値。
    pub value: [i32; 3],
    /// 保持中の参照（差し替え時に解放される）。
    pub held: Option<SharedRef>,
}

impl ValueHolder {
    /// 旧参照があれば参照数を減らし（0 なら削除）、保持を空にしてから新しい値を入れる。
    pub fn assign(&mut self, new_value: [i32; 3]) {
        if let Some(old) = self.held.take() {
            old.borrow_mut().dec_ref();
        }
        self.value = new_value;
    }
}

/// 位置データへ 2 つの float 引数を転送する。データが無ければ何もしない。
pub fn forward_range_to_data(data: Option<&mut dyn FnMut(f32, f32)>, a: f32, b: f32) {
    if let Some(f) = data {
        f(a, b);
    }
}

/// 補間器のストリーム操作シーム。
pub trait Point3Stream {
    /// 基底部分を読み込む。
    fn load_base(&mut self);
    /// 位置値を読み込む。
    fn load_value(&mut self);
    /// オブジェクトを 1 つ復元する。
    fn deserialize_object(&mut self) -> Option<SharedRef>;
    /// 基底部分を書き出す。
    fn save_base(&mut self);
    /// 位置値を書き出す。
    fn save_value(&mut self);
    /// 現在のデータへのリンク識別子を書き出す。
    fn save_link_id(&mut self, id: usize);
}

/// 読み込み: 基底→位置値→オブジェクト復元の順に行い、スロットと異なる
/// オブジェクトが来たら旧参照を解放し、新参照の参照数を増やす。
pub fn load_binary(stream: &mut dyn Point3Stream, slot: &mut Option<SharedRef>) {
    stream.load_base();
    stream.load_value();
    let new_obj = stream.deserialize_object();
    let same = match (&*slot, &new_obj) {
        (Some(a), Some(b)) => Rc::ptr_eq(a, b),
        (None, None) => true,
        _ => false,
    };
    if !same {
        if let Some(old) = slot.take() {
            old.borrow_mut().dec_ref();
        }
        *slot = new_obj;
        if let Some(n) = &*slot {
            n.borrow_mut().inc_ref();
        }
    }
}

/// 書き出し: 基底→位置値→リンク識別子の順に行う。
pub fn save_binary(stream: &mut dyn Point3Stream, slot: &Option<SharedRef>) {
    stream.save_base();
    stream.save_value();
    let id = slot.as_ref().map(|_| 1usize).unwrap_or(0);
    stream.save_link_id(id);
}

/// キーの補間種別。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyKind {
    /// 補間なし。
    NoInterp,
    /// 線形。
    Linear,
    /// ベジェ。
    Bezier,
    /// TCB。
    Tcb,
    /// オイラー。
    Euler,
    /// ステップ。
    Step,
}

/// 位置キー 1 件。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct PosKey {
    /// 時刻。
    pub time: f32,
    /// 位置。
    pub pos: [f32; 3],
}

/// 2 つの位置が異なれば true（全成分一致の否定）。
pub fn point_differs(a: [f32; 3], b: [f32; 3]) -> bool {
    a[0] != b[0] || a[1] != b[1] || a[2] != b[2]
}

/// 位置データのビュー。
#[derive(Debug, Clone, Default)]
pub struct PosData {
    /// キー列。
    pub keys: Vec<PosKey>,
    /// 補間種別。
    pub kind: KeyKind,
    /// キー 1 件のバイトサイズ（走査間隔）。
    pub key_size: u8,
    /// 参照カウント記録。
    pub ref_obj: SharedRef,
}

impl Default for KeyKind {
    fn default() -> Self {
        KeyKind::NoInterp
    }
}

/// 3 次元位置補間器。
#[derive(Debug, Clone)]
pub struct Point3Interpolator {
    /// 現在値。
    pub value: [f32; 3],
    /// 位置データ。
    pub pos_data: Option<PosData>,
    /// 最後に評価したキーの位置。
    pub last_key_index: u32,
    /// 最後に更新した時刻。
    pub last_time: f32,
}

impl Default for Point3Interpolator {
    fn default() -> Self {
        Self { value: INVALID_POINT, pos_data: None, last_key_index: 0, last_time: 0.0 }
    }
}

impl Point3Interpolator {
    /// 位置データを指定して構築する（現在値は無効位置、最終キーは 0）。
    pub fn new_with_pos_data(pos_data: PosData) -> Self {
        Self { value: INVALID_POINT, pos_data: Some(pos_data), last_key_index: 0, last_time: 0.0 }
    }

    /// ポーズ値を指定して構築する（変換データなし、最終キーは 0）。
    pub fn new_with_pose_value(pose_value: [f32; 3]) -> Self {
        Self { value: pose_value, pos_data: None, last_key_index: 0, last_time: 0.0 }
    }

    /// 定数キー列の畳み込み: データが無ければ何もしない。キーが 0 件なら
    /// データを消して現在値を無効位置へ戻す。1 件、または線形/ステップで
    /// 全キーが同値なら、データを消してその値を現在値にする。
    pub fn collapse_constant_pos_data(&mut self) {
        let data = match &self.pos_data {
            None => return,
            Some(d) => d,
        };
        let num_keys = data.keys.len() as u32;
        let kind = data.kind;
        if num_keys == 0 {
            self.pos_data = None;
            self.value = INVALID_POINT;
            return;
        }
        let first = data.keys[0].pos;
        if num_keys != 1 {
            if kind != KeyKind::Linear && kind != KeyKind::Step {
                return;
            }
            let mut all_equal = true;
            let mut i = 1usize;
            while all_equal && i < num_keys as usize {
                if point_differs(data.keys[i].pos, first) {
                    all_equal = false;
                }
                i += 1;
            }
            if !all_equal {
                return;
            }
        }
        self.pos_data = None;
        self.value = first;
    }

    /// 時刻更新: 前回と同時刻なら現在値をそのまま返し、無効位置との差で成否を決める。
    /// それ以外はキーがあれば補間シームで現在値を求め、無効位置なら失敗、
    /// そうでなければ出力へコピーして最終時刻を記録する。
    pub fn update(
        &mut self,
        time: f32,
        interpolate: &dyn Fn(f32, &PosData, &mut u32) -> [f32; 3],
    ) -> Option<[f32; 3]> {
        if self.last_time == time {
            let v = self.value;
            if v[0] != INVALID_POINT[0] || v[1] != INVALID_POINT[1] || v[2] != INVALID_POINT[2] {
                return Some(v);
            }
            return None;
        }
        if let Some(data) = &self.pos_data {
            if !data.keys.is_empty() {
                let mut idx = self.last_key_index;
                let sampled = interpolate(time, data, &mut idx);
                self.last_key_index = idx;
                self.value = sampled;
            }
        }
        if self.value[0] == INVALID_POINT[0]
            && self.value[1] == INVALID_POINT[1]
            && self.value[2] == INVALID_POINT[2]
        {
            return None;
        }
        let out = self.value;
        self.last_time = time;
        Some(out)
    }
}

