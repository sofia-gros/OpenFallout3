//! m04: 変換アウタ生成・矩形交差判定・テキスト読込・テレポート検証・
//! ハンドル更新・対象通知の下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m04.rs

use crate::reatk_b1_420000::m03::{TransformHolder, TransformNode, TransformSource};

#[cfg(test)]
#[path = "m04_tests.rs"]
mod tests;

// ================= 0x00422d70 =================

/// アウタ（ホルダを保持する外側オブジェクト）。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct OuterBox {
    /// 取り付けられたホルダ。
    pub holder: TransformHolder,
}

/// 変換アウタの生成（0x00422d70）。
///
/// トレース: 入力が無ければ空。ノード生成は 0x00422ba0 と同じ分岐
/// （原点近傍は位置のみ、それ以外は回転→位置の順に取得）で値設定まで
/// 行い、ホルダへ入れてからアウタへ取り付ける（取り付けは構造的な
/// シームとして holder フィールドへの格納で表す）。
pub fn make_outer_holder(src: Option<&TransformSource>) -> Option<OuterBox> {
    let src = src?;
    let eps = 0.01f32;
    let node = if src.x.abs() < eps && src.y.abs() < eps && src.z.abs() < eps {
        TransformNode::PositionOnly { pos: src.pos, value: src.value }
    } else {
        TransformNode::Rotated { rot: src.rot, pos: src.pos, value: src.value }
    };
    Some(OuterBox { holder: TransformHolder { node } })
}

// ================= 0x00422f80 =================

/// セル矩形（左・右・下・上）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct CellRect {
    /// 左。
    pub left: i32,
    /// 右。
    pub right: i32,
    /// 下。
    pub bottom: i32,
    /// 上。
    pub top: i32,
}

/// 箱オブジェクトの見え方（シームで得た値の組）。
#[derive(Clone, Copy, Debug)]
pub struct BoxObjView {
    /// 種別 id（+0x1C、大域定数シームと比較される）。
    pub type_id: u32,
    /// 大きさ取得シームの結果。
    pub size: [f32; 3],
    /// 位置取得シームの結果。
    pub pos: [f32; 3],
    /// 回転行列の列（列 0,1,2）。
    pub rot_cols: [[f32; 3]; 3],
}

fn vadd(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
fn vsub(a: [f32; 3], b: [f32; 3]) -> [f32; 3] {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn vscale(a: [f32; 3], s: f32) -> [f32; 3] {
    [a[0] * s, a[1] * s, a[2] * s]
}

/// 箱とセル矩形の交差判定（0x00422f80）。
///
/// トレース: オブジェクトがあり種別 id が 2 つの大域定数（引数シーム）
/// のどちらかなら、矩形（x<<12 から 4096 幅、y<<12 から 4096 高）を
/// 作り、箱の 8 隅（列ベクトル×大きさの符号組合せ、原典の並び順）を
/// 求め、面テーブル 4 面について先頭点から残り 3 点への線分を交差
/// 判定（シーム）し、1 つでも当たれば true。それ以外は false。
pub fn box_intersects_cell(
    obj: &BoxObjView,
    x: i32,
    y: i32,
    type_a: u32,
    type_b: u32,
    segment_hits: &mut dyn FnMut(&CellRect, &[f32; 3], &[f32; 3]) -> bool,
) -> bool {
    if obj.type_id == type_a || obj.type_id == type_b {
        let mut rect = CellRect::default();
        rect.left = x << 12;
        rect.right = rect.left + 4096;
        rect.bottom = y << 12;
        rect.top = rect.bottom + 4096;
        let a = vscale(obj.rot_cols[0], obj.size[0]);
        let b = vscale(obj.rot_cols[1], obj.size[1]);
        let c = vscale(obj.rot_cols[2], obj.size[2]);
        let pos = obj.pos;
        let points: [[f32; 3]; 8] = [
            vadd(vadd(vadd(pos, a), b), c),
            vsub(vadd(vadd(pos, a), b), c),
            vadd(vsub(vadd(pos, a), b), c),
            vsub(vsub(vadd(pos, a), b), c),
            vadd(vadd(vsub(pos, a), b), c),
            vsub(vadd(vsub(pos, a), b), c),
            vadd(vsub(vsub(pos, a), b), c),
            vsub(vsub(vsub(pos, a), b), c),
        ];
        let faces: [[usize; 4]; 4] = [[0, 1, 2, 4], [3, 1, 2, 7], [5, 1, 4, 7], [6, 2, 4, 7]];
        for face in &faces {
            let first = points[face[0]];
            for &j in &face[1..] {
                let second = points[j];
                if segment_hits(&rect, &first, &second) {
                    return true;
                }
            }
        }
    }
    false
}

// ================= 0x004236f0 =================

/// 種別が 7 未満のオブジェクトをリストへ追加する（0x004236f0）。
/// 追加先リストの挿入はシーム。
pub fn add_obj_if_type_below(obj_type: u32, obj: u32, insert: &mut dyn FnMut(u32)) {
    if obj_type < 7 {
        insert(obj);
    }
}

// ================= 0x004238d0 =================

/// テレポートテキストデータ（+0x00 ドア参照、+0x04 位置、+0x10 回転、+0x1C バイト。計 0x20）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TeleportText {
    /// ドア参照 id。
    pub door: u32,
    /// 位置。
    pub position: [f32; 3],
    /// 回転。
    pub rotation: [f32; 3],
    /// +0x1C のバイト。
    pub field_1c: u8,
}

/// テキスト読み取りストリームの見え方（シーム）。
#[derive(Clone, Copy, Debug)]
pub struct TextStreamView {
    /// 種別チェックの戻り値。
    pub fourcc: u32,
    /// バイト交換フラグ（+0x299）。
    pub swap_flag: u8,
    /// 読み取られた 0x20 バイト分のデータ。
    pub data: TeleportText,
}

/// テレポートテキストの読み込み（0x004238d0）。
///
/// トレース: 入力が無ければ戻る。種別が 0x4C455458 でなければ戻る。
/// 0x20 バイトを一時データへ読み（シームの data）、交換フラグが
/// 非ゼロなら一時データへバイト交換（シーム）を掛け、ドア・位置・
/// 回転・+0x1C の順に自分へ複写する。
pub fn load_teleport_text(
    own: &mut TeleportText,
    src: Option<&TextStreamView>,
    byte_swap: &mut dyn FnMut(&mut TeleportText),
) {
    let src = match src {
        Some(s) => s,
        None => return,
    };
    if src.fourcc != 0x4C45_5458 {
        return;
    }
    let mut d = src.data;
    if src.swap_flag != 0 {
        byte_swap(&mut d);
    }
    own.door = d.door;
    own.position = d.position;
    own.rotation = d.rotation;
    own.field_1c = d.field_1c;
}

// ================= 0x00423980 =================

/// テレポートデータ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TeleportData {
    /// フォーム id。
    pub form_id: u32,
    /// 解決された参照 id。
    pub reference: u32,
    /// 位置。
    pub position: [f32; 3],
    /// 角度。
    pub angles: [f32; 3],
}

/// 基底情報（シームで得る）。
#[derive(Clone, Debug, PartialEq)]
pub struct TypeInfo {
    /// 基底の種別。
    pub base_type: u32,
    /// 種別名テーブルからの名前。
    pub table_name: String,
    /// 基底の名前。
    pub base_name: String,
    /// 基底の id。
    pub base_id: u32,
}

/// テレポート検証のエラー報告（シームへ渡す）。
#[derive(Clone, Debug, PartialEq)]
pub enum TeleportError {
    /// 参照が引けなかった（解決済み id 付き）。
    MissingRef(u32),
    /// 基底種別が 0x1c でなかった。
    WrongType {
        /// 解決済み id。
        resolved: u32,
        /// 種別名。
        table_name: String,
        /// 基底名。
        base_name: String,
        /// 基底 id。
        base_id: u32,
    },
    /// 位置が有限でなかった。
    BadPosition,
    /// 角度が有限でなかった。
    BadAngles,
}

/// テレポートデータの検証（0x00423980）。
///
/// トレース: フォーム id を再割当（シーム）して参照を解決（シーム）。
/// 引けなければエラーを報告して false。基底種別が 0x1c でなければ
/// 名前付きエラーを報告し、参照を 0 に戻して false。位置・角度に
/// ついて有限でない成分があればエラーを報告し、定数シームの値へ
/// 置き換える（処理は続行）。最後に true。
#[allow(clippy::too_many_arguments)]
pub fn validate_teleport(
    data: &mut TeleportData,
    remap_id: &mut dyn FnMut(&mut u32, i32),
    arg_context: &mut dyn FnMut(i32) -> i32,
    resolve_ref: &mut dyn FnMut(u32) -> u32,
    type_info: &mut dyn FnMut(u32) -> TypeInfo,
    zero_vec: [f32; 3],
    report: &mut dyn FnMut(TeleportError),
) -> bool {
    let mut resolved = data.form_id;
    let ctx = arg_context(-1);
    remap_id(&mut resolved, ctx);
    data.reference = resolve_ref(resolved);
    if data.reference == 0 {
        report(TeleportError::MissingRef(resolved));
        return false;
    }
    let info = type_info(data.reference);
    if info.base_type != 0x1c {
        report(TeleportError::WrongType {
            resolved,
            table_name: info.table_name,
            base_name: info.base_name,
            base_id: info.base_id,
        });
        data.reference = 0;
        return false;
    }
    let p = data.position;
    if !p[0].is_finite() || !p[1].is_finite() || !p[2].is_finite() || p[0].is_nan() || p[1].is_nan() || p[2].is_nan() {
        report(TeleportError::BadPosition);
        data.position = zero_vec;
    }
    let a = data.angles;
    if !a[0].is_finite() || !a[1].is_finite() || !a[2].is_finite() || a[0].is_nan() || a[1].is_nan() || a[2].is_nan() {
        report(TeleportError::BadAngles);
        data.angles = zero_vec;
    }
    true
}

// ================= 0x00423c80 =================

/// 参照ハンドル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct RefHandle {
    /// 参照 id。
    pub refr: u32,
}

/// 参照ハンドルの再解決（0x00423c80）。
///
/// トレース: 参照が null でなければ、id で引き直して型変換した結果
/// （シーム）で参照を置き換える。
pub fn refresh_ref_handle(handle: &mut RefHandle, resolve: &mut dyn FnMut(u32) -> u32) {
    if handle.refr != 0 {
        handle.refr = resolve(handle.refr);
    }
}

// ================= 0x00423d80 =================

/// 対象保持者（+0x3C に対象 id）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct TargetHolder {
    /// 対象 id（0 = なし）。
    pub target: u32,
}

/// 対象への通知（0x00423d80）。
///
/// トレース: 引数の保持者が無効（0）なら何もしない。自分の保持者の
/// 対象があれば、検査（シーム）が非ゼロのとき通知（シーム）する。
/// 次に引数の保持者の対象についても同じことをする。順序は自分の
/// 保持者が先。
pub fn notify_targets(
    own_holder: Option<u32>,
    holders: &[TargetHolder],
    arg_holder: u32,
    value: i32,
    check: &mut dyn FnMut(u32) -> i32,
    notify: &mut dyn FnMut(u32, i32),
) {
    if arg_holder == 0 {
        return;
    }
    if let Some(h) = own_holder {
        let t = holders[(h - 1) as usize].target;
        if t != 0 && check(t) != 0 {
            notify(t, value);
        }
    }
    let t2 = holders[(arg_holder - 1) as usize].target;
    if t2 != 0 && check(t2) != 0 {
        notify(t2, value);
    }
}

// ================= 0x00423f80 =================

/// 仮想スロット 10 の呼び出し（0x00423f80）。呼び先はシーム。
pub fn call_vtable_slot10(slot: &mut dyn FnMut()) {
    slot();
}
