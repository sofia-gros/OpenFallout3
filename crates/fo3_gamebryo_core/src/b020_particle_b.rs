//! B020: 単精度モディファイアコントローラ、放射フィールド
//! モディファイア、ループ時リセットコントローラの下書き。

use crate::b020_shared::{swap_ref_slot, RefCountedModel, StringArrayModel};

// ---------------------------------------------------------------------------
// 単精度モディファイアコントローラ
// ---------------------------------------------------------------------------

/// 単精度コントローラの名前テーブルの識別トークン。
pub const FLOAT_CTLR_NAME_TOKEN: u32 = 0x012026d8;

/// 名前テーブルの識別トークンを返す。
pub fn float_ctlr_name_token() -> u32 {
    FLOAT_CTLR_NAME_TOKEN
}

/// オブジェクトのリンク付け。
///
/// 基底リンクシームの後、版数が 0x0a010068 未満の場合のみ、
/// 読み込み済みオブジェクト取得シームと補間子構築シームで新しい
/// 補間子を作り、参照カウント付きスロットを差し替える。
pub fn link_float_controller(
    interpolator_slot: &mut Option<RefCountedModel>,
    stream_version: u32,
    base_link: &dyn Fn(),
    get_loaded_object: &dyn Fn() -> u32,
    construct_interpolator: &dyn Fn(u32) -> RefCountedModel,
) {
    base_link();
    if stream_version < 0x0a010068 {
        let loaded = get_loaded_object();
        let new_interpolator = construct_interpolator(loaded);
        swap_ref_slot(interpolator_slot, Some(new_interpolator));
    }
}

/// 補間子の振る舞いを表すシーム。
pub trait InterpolatorSeam {
    /// 常時更新フラグ。
    fn always_update(&self) -> bool;
    /// 時刻と対象に対する補間評価。成功すれば値を返す。
    fn update(&self, controller_time: f32) -> Option<f32>;
}

/// コントローラの時刻更新。
///
/// フラグ 0x20 が立っていればコントローラ時刻を外部時刻定数
/// （引数で受ける）へ設定する。そうでなければ前進シームを呼び、
/// 前進した場合のみ補間子を評価する: 補間子が無いか常時更新で
/// なければ何もせず、補間子があれば評価し、成功すれば対象設定
/// シームへ値を渡す。
#[allow(clippy::too_many_arguments)]
pub fn update_float_controller(
    object_flags: u32,
    controller_time: &mut f32,
    global_time_value: f32,
    advance: &dyn Fn(f32) -> bool,
    time_arg: f32,
    interpolator: Option<&dyn InterpolatorSeam>,
    set_target_value: &dyn Fn(f32),
) {
    let flagged = (object_flags & 0x20) != 0;
    if flagged {
        *controller_time = global_time_value;
    } else if advance(time_arg) {
        match interpolator {
            None => return,
            Some(interp) => {
                if !interp.always_update() {
                    return;
                }
                if let Some(value) = interp.update(*controller_time) {
                    set_target_value(value);
                }
            }
        }
    }
}

/// 補間子への値設定。
///
/// 補間子が空なら変換結果も空。変換シームで得た対象へ、値取得
/// シームで得た単精度値を設定シームで書き込む。
pub fn set_interpolator_float_value(
    has_interpolator: bool,
    dynamic_cast: &dyn Fn() -> Option<u32>,
    get_value: &dyn Fn() -> f32,
    set_float_value: &dyn Fn(u32, f32),
) {
    let casted = if !has_interpolator { None } else { dynamic_cast() };
    let value = get_value();
    if let Some(target) = casted {
        set_float_value(target, value);
    }
}

/// 単精度コントローラのビューア文字列追加。
///
/// 基底追加シームの後、名前文字列を、件数が容量以上なら
/// 件数＋成長量へ容量を広げてから件数位置へ配置する。
pub fn append_float_ctlr_strings(
    out: &mut StringArrayModel,
    base_append: &dyn Fn(&mut StringArrayModel),
    make_name: &dyn Fn(u32) -> String,
) {
    base_append(out);
    let text = make_name(FLOAT_CTLR_NAME_TOKEN);
    let size = out.size;
    if size >= out.alloc {
        out.set_size(size + out.grow_by);
    }
    out.set_at(size, text);
    out.size += 1;
}

// ---------------------------------------------------------------------------
// 放射フィールドモディファイア
// ---------------------------------------------------------------------------

/// 3 成分ベクトル。
pub type Point3 = [f32; 3];

/// 放射フィールドモディファイアの名前テーブルの識別トークン。
pub const RADIAL_FIELD_NAME_TOKEN: u32 = 0x012026b0;

/// パーティクルごとの値情報。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RadialParticleInfo {
    /// 時刻基準値（年齢計算の減算元）。
    pub z_value: f32,
    /// 蓄積される値ベクトル。
    pub value: Point3,
}

/// 放射フィールドの更新。
///
/// フィールド変換と対象変換から差分平行移動を求めるシームを先に
/// 呼ぶ。有効頂点数だけ粒子を走査し、経過時間（現在時刻 − 基準値）が
/// 0 でない粒子についてのみ位置カーソルを進め、位置から差分平行移動を
/// 引いたものへ経過時間×影響度を掛け、粒子の値へ加算する。
/// 位置カーソルは経過時間が 0 の粒子では進まない。
pub fn update_radial_field(
    influence: f32,
    time: f32,
    delta_translation: Point3,
    positions: &[Point3],
    infos: &mut [RadialParticleInfo],
) {
    let mut cursor = 0usize;
    for info in infos.iter_mut() {
        let dt = time - info.z_value;
        if dt != 0.0 {
            let mut world = positions[cursor];
            cursor += 1;
            for k in 0..3 {
                world[k] -= delta_translation[k];
            }
            let s = dt * influence;
            for k in 0..3 {
                world[k] *= s;
                info.value[k] += world[k];
            }
        }
    }
}

/// 放射フィールドモディファイアの状態。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct RadialFieldModifier {
    /// 影響範囲半径。
    pub bound_radius: f32,
    /// 種別値（ビューア文字列で RadialType として出る値）。
    pub radial_type: f32,
}

/// 放射フィールドのバイナリ読み込み。
///
/// 基底読み込みシームの後、4 バイトで影響範囲半径を読み取る。
pub fn load_radial_field(
    modifier: &mut RadialFieldModifier,
    base_load: &dyn Fn(&mut RadialFieldModifier),
    read_f32: &dyn Fn() -> f32,
) {
    base_load(modifier);
    modifier.bound_radius = read_f32();
}

/// 放射フィールドのバイナリ書き出し。
///
/// 基底書き出しシームの後、種別値フィールドを書き出すシームを呼ぶ。
pub fn save_radial_field(
    modifier: &RadialFieldModifier,
    base_save: &dyn Fn(&RadialFieldModifier),
    write_f32: &dyn Fn(f32),
) {
    base_save(modifier);
    write_f32(modifier.radial_type);
}

/// 放射フィールドのビューア文字列追加。
///
/// 基底追加シーム、名前エントリ、種別値エントリの順に追加する。
pub fn append_radial_field_strings(
    modifier: &RadialFieldModifier,
    out: &mut Vec<String>,
    base_append: &dyn Fn(&mut Vec<String>),
    make_name: &dyn Fn(u32) -> String,
    make_float: &dyn Fn(&str, f32) -> String,
) {
    base_append(out);
    out.push(make_name(RADIAL_FIELD_NAME_TOKEN));
    out.push(make_float("RadialType", modifier.radial_type));
}

/// 放射フィールド系オブジェクトの初期値。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct RadialFieldDefaults {
    /// 整数フィールド 1（初期値 0）。
    pub field_a: i32,
    /// 単精度フィールド 1（初期値 0.0）。
    pub field_b: f32,
    /// 単精度フィールド 2（初期値 0.0）。
    pub field_c: f32,
    /// 整数フィールド 2（初期値 0）。
    pub field_d: i32,
    /// 単精度フィールド 3（初期値 0.0）。
    pub field_e: f32,
    /// 単精度フィールド 4（初期値 0.0）。
    pub field_f: f32,
    /// 仮想関数テーブルの識別トークン。
    pub vtable_token: u32,
}

/// 初期値の構築。6 フィールドはすべて 0 系で、仮想関数テーブル
/// 識別子はトレース由来のアドレス値である。
pub fn radial_field_defaults() -> RadialFieldDefaults {
    RadialFieldDefaults {
        field_a: 0,
        field_b: 0.0,
        field_c: 0.0,
        field_d: 0,
        field_e: 0.0,
        field_f: 0.0,
        vtable_token: 0x010c0b5c,
    }
}

// ---------------------------------------------------------------------------
// ループ時リセットコントローラ
// ---------------------------------------------------------------------------

/// リセットコントローラの名前テーブルの識別トークン。
pub const RESET_ON_LOOP_NAME_TOKEN: u32 = 0x012026a8;
/// 対象種別判定で比較する種別情報の識別トークン。
pub const RESET_TARGET_RTTI_TOKEN: u32 = 0x01202538;

/// 名前テーブルの識別トークンを返す。
pub fn reset_on_loop_name_token() -> u32 {
    RESET_ON_LOOP_NAME_TOKEN
}

/// 対象種別の判定。
///
/// 対象が無ければ偽。対象の種別情報チェーン（基底へのリンク列）を
/// たどり、対象トークンに一致するものがあれば真。
pub fn is_reset_target_of_type(target_rtti_chain: Option<&[u32]>) -> bool {
    let chain = match target_rtti_chain {
        None => return false,
        Some(c) => c,
    };
    chain.iter().any(|&token| token == RESET_TARGET_RTTI_TOKEN)
}

/// 複製可能オブジェクトの生成。
///
/// 確保シーム（サイズ 0x38）が成功すれば基底構築シーム、時刻
/// フィールドへの最小値設定、仮想関数テーブル識別子設定、複製処理
/// シームの順に進める。失敗した場合は空のまま複製処理シームを
/// 呼んでから空を返す。
pub fn create_reset_cloneable(
    argument: u32,
    allocate: &dyn Fn() -> Option<u32>,
    base_construct: &dyn Fn(u32),
    process_clone: &dyn Fn(Option<u32>, u32),
    set_time_field: &dyn Fn(u32, f32),
    set_vtable: &dyn Fn(u32, u32),
) -> Option<u32> {
    let object = allocate();
    match object {
        Some(id) => {
            base_construct(id);
            set_time_field(id, f32::MIN);
            set_vtable(id, 0x010be8e4);
            process_clone(object, argument);
        }
        None => {
            process_clone(None, argument);
        }
    }
    object
}

/// ループ時リセットの更新。
///
/// フラグの下位ビット群から 0x6 を落とす（マスク 0xfff9）。
/// 対象がある場合のみ基底更新シームを呼び、それが 0 を返したら:
/// 現在値が基準定数（引数で受ける倍精度値）と等しければ開始値へ戻し、
/// 現在値が開始値より大きければ対象の通知バイトを立て、最後に
/// 現在値を開始値へ更新する。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ResetOnLoopState {
    /// フラグ。
    pub flags: u32,
    /// 開始値。
    pub start_value: f64,
    /// 現在値。
    pub current_value: f64,
    /// 対象の有無。
    pub has_target: bool,
}

/// ループ時リセット更新の本体。通知バイトを立てるべき場合は真を返す。
pub fn update_reset_on_loop(
    state: &mut ResetOnLoopState,
    value: f32,
    sentinel: f64,
    base_update: &dyn Fn(f32) -> i32,
) -> bool {
    state.flags &= 0xfff9;
    let mut notify = false;
    if state.has_target {
        if base_update(value) == 0 {
            if state.current_value == sentinel {
                state.current_value = state.start_value;
            }
            if state.current_value > state.start_value {
                notify = true;
            }
            state.current_value = state.start_value;
        }
    }
    notify
}

/// リセットコントローラのビューア文字列追加。
///
/// 基底追加シームの後、名前文字列を、件数が容量以上なら
/// 件数＋成長量へ容量を広げてから件数位置へ配置する。
pub fn append_reset_on_loop_strings(
    out: &mut StringArrayModel,
    base_append: &dyn Fn(&mut StringArrayModel),
    make_name: &dyn Fn(u32) -> String,
) {
    base_append(out);
    let text = make_name(RESET_ON_LOOP_NAME_TOKEN);
    let size = out.size;
    if size >= out.alloc {
        out.set_size(size + out.grow_by);
    }
    out.set_at(size, text);
    out.size += 1;
}
