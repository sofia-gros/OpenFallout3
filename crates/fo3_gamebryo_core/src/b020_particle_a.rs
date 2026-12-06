//! B020: 空気摩擦コントローラ、成長フェードモディファイア、
//! モディファイア有効化コントローラの下書き。
//!
//! 計算順序は台帳要素トレース通り。未モデル化の呼び出しはシームで受ける。

use crate::b020_shared::{swap_ref_slot, RefCountedModel, StringArrayModel};

// ---------------------------------------------------------------------------
// 空気摩擦コントローラ
// ---------------------------------------------------------------------------

/// チェーン走査で探す対象モディファイアの識別トークン。
pub const AIR_FRICTION_TARGET_TOKEN: u32 = 0x012027a8;
/// 空気摩擦コントローラの名前テーブルの識別トークン。
pub const AIR_FRICTION_NAME_TOKEN: u32 = 0x012027b8;

/// 後続モディファイアの存在判定。
///
/// 対象がパーティクルシステムでなければ偽。対象からモディファイアを
/// 取得できなければ偽。取得したモディファイアから次リンクをたどり、
/// 対象トークンに一致するものがあれば真、尽きれば偽。
pub fn has_modifier_after(
    is_target_particle_system: bool,
    first_modifier: Option<u32>,
    next_of: &dyn Fn(u32) -> Option<u32>,
) -> bool {
    if !is_target_particle_system {
        return false;
    }
    let modifier = match first_modifier {
        None => return false,
        Some(m) => m,
    };
    let mut item = next_of(modifier);
    while let Some(current) = item {
        if current == AIR_FRICTION_TARGET_TOKEN {
            return true;
        }
        item = next_of(current);
    }
    false
}

/// 空気摩擦値の設定。
///
/// 値を 0.0 未満なら 0.0 へ、1.0 超なら 1.0 へ丸めてから対象へ書く。
pub fn set_air_friction(target_value: &mut f32, value: f32) {
    let mut clamped = value;
    if 0.0 > clamped {
        clamped = 0.0;
    }
    if 1.0 < clamped {
        clamped = 1.0;
    }
    *target_value = clamped;
}

/// 2 引数の判定関数への単純な転送。
pub fn forward_two_int_check(delegate: &dyn Fn(i32, i32) -> bool, a: i32, b: i32) -> bool {
    delegate(a, b)
}

/// 名前テーブルの識別トークンを返す。
pub fn air_friction_name_token() -> u32 {
    AIR_FRICTION_NAME_TOKEN
}

/// 空気摩擦コントローラのビューア文字列追加。
///
/// 基底追加シームの後、名前文字列を追加する。件数が容量以上なら
/// 件数＋成長量まで容量を広げてから、件数位置へ配置する。
pub fn append_air_friction_strings(
    out: &mut StringArrayModel,
    base_append: &dyn Fn(&mut StringArrayModel),
    make_name: &dyn Fn(u32) -> String,
) {
    base_append(out);
    let text = make_name(AIR_FRICTION_NAME_TOKEN);
    let size = out.size;
    if size >= out.alloc {
        out.set_size(size + out.grow_by);
    }
    out.set_at(size, text);
    out.size += 1;
}

// ---------------------------------------------------------------------------
// 成長フェードモディファイア
// ---------------------------------------------------------------------------

/// 成長フェードモディファイアの状態。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GrowFadeModifier {
    /// 成長にかかる時間。
    pub growth_time: f32,
    /// 成長対象の世代上限。
    pub grow_generation_limit: u16,
    /// フェードにかかる時間。
    pub fade_duration: f32,
    /// フェード対象の世代上限。
    pub fade_generation_limit: u16,
    /// 基準スケール。
    pub initial_scale: f32,
}

/// 成長フェードモディファイアの名前テーブルの識別トークン。
pub const GROW_FADE_NAME_TOKEN: u32 = 0x012026f8;

/// 名前テーブルの識別トークンを返す。
pub fn grow_fade_name_token() -> u32 {
    GROW_FADE_NAME_TOKEN
}

/// パーティクル情報（世代・年齢・寿命のみをモデル化）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct GrowFadeParticle {
    /// 世代。
    pub generation: u16,
    /// 年齢。
    pub age: f32,
    /// 寿命。
    pub life_span: f32,
}

/// パーティクルスケールの一括計算。
///
/// 基準スケールからの差分（1.0 − 基準スケール）に対し、成長係数と
/// フェード係数の小さい方を掛けて基準スケールを加える。成長係数は
/// 世代が成長世代上限に一致し年齢が成長時間未満のとき年齢／成長時間、
/// フェード係数は世代がフェード世代上限に一致し残り寿命がフェード
/// 時間未満のとき残り寿命／フェード時間、それ以外は 1.0。
/// 結果は下限値で丸めてから書き込む。下限値はトレースでは外部定数の
/// ため引数で受け取る。
pub fn compute_particle_scales(
    modifier: &GrowFadeModifier,
    particles: &[GrowFadeParticle],
    scales: &mut [f32],
    scale_floor: f32,
) {
    let scale_range = 1.0 - modifier.initial_scale;
    for (i, particle) in particles.iter().enumerate() {
        let mut fade = 1.0f32;
        if particle.generation == modifier.grow_generation_limit
            && particle.age < modifier.growth_time
            && modifier.growth_time != 0.0
        {
            fade = particle.age / modifier.growth_time;
        }
        let mut grow = 1.0f32;
        let remaining = particle.life_span - particle.age;
        if particle.generation == modifier.fade_generation_limit
            && remaining < modifier.fade_duration
            && modifier.fade_duration != 0.0
        {
            grow = remaining / modifier.fade_duration;
        }
        let ratio = if grow > fade { fade } else { grow };
        let mut scale = ratio * scale_range + modifier.initial_scale;
        if scale < scale_floor {
            scale = scale_floor;
        }
        scales[i] = scale;
    }
}

/// 成長フェードモディファイアの複製生成。
///
/// 確保シーム、複製初期化シーム、5 フィールドのコピーの順。
/// 確保失敗時の原典は空への書き込み（未定義動作）へ進むため、
/// その経路は一致対象外として再現せず、空をそのまま返す。
pub fn clone_grow_fade(
    source: &GrowFadeModifier,
    allocate: &dyn Fn() -> Option<GrowFadeModifier>,
    copy_member_data: &dyn Fn(&mut GrowFadeModifier, &GrowFadeModifier),
) -> Option<GrowFadeModifier> {
    let mut created = allocate()?;
    copy_member_data(&mut created, source);
    created.growth_time = source.growth_time;
    created.grow_generation_limit = source.grow_generation_limit;
    created.fade_duration = source.fade_duration;
    created.fade_generation_limit = source.fade_generation_limit;
    created.initial_scale = source.initial_scale;
    Some(created)
}

/// 成長フェード読み込み用の値供給シーム。
pub trait GrowFadeSource {
    /// 単精度値を 1 つ読む。
    fn load_f32(&mut self) -> f32;
    /// 16 ビット値を 1 つ読む。
    fn load_u16(&mut self) -> u16;
}

/// 成長フェードモディファイアのバイナリ読み込み。
///
/// 基底読み込みシームの後、成長時間、成長世代、フェード時間、
/// フェード世代、基準スケールの順に読み取る。
pub fn load_grow_fade(
    modifier: &mut GrowFadeModifier,
    base_load: &dyn Fn(&mut GrowFadeModifier),
    source: &mut dyn GrowFadeSource,
) {
    base_load(modifier);
    modifier.growth_time = source.load_f32();
    modifier.grow_generation_limit = source.load_u16();
    modifier.fade_duration = source.load_f32();
    modifier.fade_generation_limit = source.load_u16();
    modifier.initial_scale = source.load_f32();
}

/// 成長フェードモディファイアのビューア文字列追加。
///
/// 基底追加シーム、名前エントリの後、5 フィールドを名前付きで追加する。
pub fn append_grow_fade_strings(
    modifier: &GrowFadeModifier,
    out: &mut Vec<String>,
    base_append: &dyn Fn(&mut Vec<String>),
    make_name: &dyn Fn(u32) -> String,
    make_float: &dyn Fn(&str, f32) -> String,
    make_u16: &dyn Fn(&str, u16) -> String,
) {
    base_append(out);
    out.push(make_name(GROW_FADE_NAME_TOKEN));
    out.push(make_float("Grow Time", modifier.growth_time));
    out.push(make_u16("Grow Generation", modifier.grow_generation_limit));
    out.push(make_float("Fade Time", modifier.fade_duration));
    out.push(make_u16("Fade Generation", modifier.fade_generation_limit));
    out.push(make_float("Base Scale", modifier.initial_scale));
}

// ---------------------------------------------------------------------------
// モディファイア有効化コントローラ
// ---------------------------------------------------------------------------

/// 有効化コントローラのモデル（仮想関数テーブル識別子のみ）。
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct ModifierActiveController {
    /// 仮想関数テーブルの識別トークン。
    pub vtable_token: u32,
}

/// 有効化コントローラの構築。
///
/// 基底構築シームの後、仮想関数テーブル識別子を設定して返す。
/// 識別子はトレース由来のアドレス値である。
pub fn construct_modifier_active_controller(
    base_construct: &dyn Fn(&mut ModifierActiveController),
) -> ModifierActiveController {
    let mut controller = ModifierActiveController::default();
    base_construct(&mut controller);
    controller.vtable_token = 0x010c0d2c;
    controller
}

/// 有効化対象の現在値バイトの取得。
///
/// 対象バイト列のオフセット 0x14 のバイトを出力へ書く。
pub fn get_active_byte(target_bytes: &[u8], out: &mut u8) {
    *out = target_bytes[0x14];
}

/// 有効化対象の値設定。
///
/// 対象バイト列のオフセット 0x14 の現在値が引数の下位バイトと
/// 異なる場合のみ、設定シームを呼ぶ。
pub fn set_active_byte(target_bytes: &[u8], value: u32, apply: &dyn Fn(u32)) {
    if target_bytes[0x14] != value as u8 {
        apply(value);
    }
}

/// 真偽問い合わせ結果からのオブジェクト生成。
///
/// 問い合わせシームで真偽値を得て、確保シーム（サイズ 0x18）が
/// 成功すれば構築シームで組み立てて返し、失敗すれば空を返す。
pub fn create_from_bool_query(
    query_value: &dyn Fn() -> bool,
    allocate: &dyn Fn() -> Option<u32>,
    construct: &dyn Fn(u32, bool) -> u32,
) -> Option<u32> {
    let value = query_value();
    let allocated = allocate()?;
    Some(construct(allocated, value))
}

/// バージョン上限チェック付きの所有オブジェクト差し替え。
///
/// 基底シームの後、引数の版数フィールドが 0x0a010068 以上なら
/// 何もしない。未満なら取得元シームから新しいオブジェクトを作り、
/// 参照カウント付きスロットを差し替える。
pub fn replace_owned_object(
    slot: &mut Option<RefCountedModel>,
    arg_version: u32,
    base_call: &dyn Fn(),
    get_source: &dyn Fn() -> u32,
    allocate_and_construct: &dyn Fn(u32) -> Option<RefCountedModel>,
) {
    base_call();
    if arg_version >= 0x0a010068 {
        return;
    }
    let source = get_source();
    let new_object = allocate_and_construct(source);
    swap_ref_slot(slot, new_object);
}
