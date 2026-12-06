//! テクスチャフリップコントローラ群の下書き。
//!
//! 参照カウンタ付きテクスチャ配列、遅延書式化される表示値、
//! ストリームへの登録・保存・読み込み、旧形式キー生成を、
//! ストリームや割当をシームとして明示して表す。

use std::cell::Cell;
use std::rc::Rc;

/// 参照カウンタ付きテクスチャの共有表現。
#[derive(Debug)]
pub struct SharedTexture {
    /// 参照カウンタ。
    pub ref_count: Cell<i32>,
    /// 解放済みかどうか。
    pub released: Cell<bool>,
}

impl SharedTexture {
    /// 参照カウンタ1で生成する。
    pub fn new() -> Rc<Self> {
        Rc::new(Self { ref_count: Cell::new(1), released: Cell::new(false) })
    }
    /// 参照を増やす。
    pub fn add_ref(&self) {
        self.ref_count.set(self.ref_count.get() + 1);
    }
    /// 参照を減らし、0になったら解放済みにする。解放したら真を返す。
    pub fn release(&self) -> bool {
        let next = self.ref_count.get() - 1;
        self.ref_count.set(next);
        if next == 0 {
            self.released.set(true);
            return true;
        }
        false
    }
}

impl Default for SharedTexture {
    fn default() -> Self {
        Self { ref_count: Cell::new(1), released: Cell::new(false) }
    }
}

/// フラグ付き破棄を行うプロキシ（確保サイズ 0x54）。
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct FlaggedProxy {
    /// 基底の破棄処理が済んだかどうか。
    pub base_destroyed: bool,
}

/// フラグの第0ビットが立っている場合だけ解放関数（サイズ 0x54）を呼ぶ。
///
/// 順序: 基底の破棄処理を常に行い、その後でフラグを判定する。
pub fn destroy_proxy_if_flagged(proxy: &mut FlaggedProxy, flags: u32, on_free: &mut dyn FnMut(usize)) -> bool {
    proxy.base_destroyed = true;
    if flags & 1 != 0 {
        on_free(0x54);
        return true;
    }
    false
}

/// ハッシュサイズ37のマップ構築結果。
#[derive(Debug)]
pub struct HashMap37 {
    /// 段階2まで進んだ型タグ段階。
    pub tag_stage: u8,
    /// ハッシュ表の大きさ（37固定）。
    pub hash_size: u32,
    /// 要素数（初期値は0）。
    pub count: u32,
    /// 0で埋められたハッシュ表。
    pub table: Vec<Option<u32>>,
    /// コピーフラグ（初期値は偽）。
    pub copy_flag: bool,
}

/// ハッシュ表を37要素ぶん確保して0で埋め、マップを構築する。
pub fn construct_hash_map_37() -> HashMap37 {
    HashMap37 { tag_stage: 2, hash_size: 37, count: 0, table: vec![None; 37], copy_flag: false }
}

/// 倍精度フィールドを単精度へ変換して書き出す値ホルダ。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FloatValueHolder {
    /// 倍精度の保持値。
    pub value: f64,
}

impl FloatValueHolder {
    /// 保持値を単精度へ変換して書き出す。
    pub fn get_float_value(&self, out: &mut f32) {
        *out = self.value as f32;
    }
}

/// 生成される補間器の表現。
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CreatedInterpolator {
    /// マネージャ制御かどうか。
    pub manager_controlled: bool,
    /// 重みしきい値。
    pub weight_threshold: f32,
    /// 配列サイズ。
    pub array_size: u8,
    /// オブジェクトフラグ（生成直後にビット1が立つ）。
    pub object_flags: u32,
}

/// 補間器を生成する。生成直後にオブジェクトフラグへ2を立てる。
///
/// 注: 索引と累積フラグの引数はコンストラクタへ渡されない。
pub fn create_interpolator(manager_controlled: bool, weight_threshold: f32, array_size: u8) -> CreatedInterpolator {
    let mut interp = CreatedInterpolator { manager_controlled, weight_threshold, array_size, object_flags: 0 };
    interp.object_flags |= 2;
    interp
}

/// 10進書式化された表示値を遅延生成するホルダ。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormattedValueHolder {
    /// 表示対象の符号なし整数。
    pub value: u32,
    /// 生成済みの書式化文字列（未生成なら空）。
    pub formatted: Option<String>,
}

impl FormattedValueHolder {
    /// 書式化文字列を返す。未生成なら15バイトのバッファへ10進書式で生成して保持する。
    pub fn get_formatted_value(&mut self) -> &str {
        if self.formatted.is_none() {
            self.formatted = Some(format!("{}", self.value));
        }
        self.formatted.as_deref().unwrap_or("")
    }
}

/// テクスチャ群をストリームへ登録する。
///
/// 先行する基底登録が失敗したら即座に偽を返し、成功したら
/// 非空のテクスチャだけを順に登録して真を返す。
pub fn register_flip_textures(base_ok: bool, textures: &[Option<Rc<SharedTexture>>], register: &mut dyn FnMut(&Rc<SharedTexture>)) -> bool {
    if !base_ok {
        return false;
    }
    for texture in textures.iter().flatten() {
        register(texture);
    }
    true
}

/// フリップ位置の決定結果。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum FlipUpdateOutcome {
    /// 早期終了し、位置は変わらない。
    EarlyReturn,
    /// 補間器が値を更新しなかった。
    NoValue,
    /// 決定した位置。
    Position(usize),
}

/// フリップ位置を決定する中核計算。
///
/// 順序: マネージャ制御なら制御時刻をグローバル時刻で置き換える。そうでなく、
/// 時刻前進に成功し、かつ補間器が無いか常時更新でなければ早期終了する。
/// 補間器が値を返したら、値に位置バイアスを加えて符号なし整数化し、
/// テクスチャ数以上なら末尾へ丸める。
#[allow(clippy::too_many_arguments)]
pub fn flip_update_position(
    manager_controlled: bool,
    global_time: f32,
    advance_ok: bool,
    has_interpolator: bool,
    always_update: bool,
    update_value: Option<f32>,
    position_bias: f32,
    texture_count: usize,
    controller_time: &mut f32,
) -> FlipUpdateOutcome {
    if manager_controlled {
        *controller_time = global_time;
    } else if advance_ok && (!has_interpolator || !always_update) {
        return FlipUpdateOutcome::EarlyReturn;
    }
    if !has_interpolator {
        return FlipUpdateOutcome::NoValue;
    }
    match update_value {
        None => FlipUpdateOutcome::NoValue,
        Some(value) => {
            let mut position = (value + position_bias) as usize;
            if position >= texture_count {
                position = texture_count - 1;
            }
            FlipUpdateOutcome::Position(position)
        }
    }
}

/// 保存操作の記録。
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum FlipSaveOp {
    /// 基底部分の保存。
    SaveBase,
    /// 対象フィールドの保存。
    SaveResultField,
    /// 個数（2バイト値を4バイト幅で書き込む）。
    WriteCount(u32),
    /// テクスチャへのリンク保存（添字順）。
    SaveLink(usize),
}

/// フリップコントローラをストリームへ保存する操作列を返す。
///
/// 順序: 基底保存 → フィールド保存 → 個数を書き込む → 各テクスチャのリンクを順に保存する。
pub fn flip_save_ops(texture_count: u16) -> Vec<FlipSaveOp> {
    let mut ops = vec![FlipSaveOp::SaveBase, FlipSaveOp::SaveResultField, FlipSaveOp::WriteCount(texture_count as u32)];
    for i in 0..texture_count as usize {
        ops.push(FlipSaveOp::SaveLink(i));
    }
    ops
}

/// 型階層チェーンに目標が含まれるかを調べる。
///
/// 対象が無い、または先頭の型情報が無い場合は偽。チェーンを基底方向へ辿り、
/// 目標と一致したら真、末尾まで一致しなければ偽を返す。
pub fn rtti_chain_contains(chain: &[u32], target: u32, target_present: bool, head_present: bool) -> bool {
    if !target_present || !head_present {
        return false;
    }
    chain.iter().any(|&entry| entry == target)
}

/// 旧形式の等間隔キー列。
#[derive(Clone, Debug, PartialEq)]
pub struct LegacyFloatKeys {
    /// （時刻, 値）のキー列。末尾に余分な1キーが付く。
    pub keys: Vec<(f32, f32)>,
    /// 開始時刻。
    pub range_start: f32,
    /// 最終キーの時刻。
    pub range_end: f32,
}

/// 旧形式読み込みで等間隔キーを生成する。
///
/// 個数が0なら何も生成しない。キー i は時刻 = 開始 + i*間隔、値 = i。
/// 末尾キーは時刻 = 開始 + 個数*間隔、値 = 個数-1。
pub fn build_legacy_float_keys(start: f32, step: f32, count: u32) -> Option<LegacyFloatKeys> {
    if count == 0 {
        return None;
    }
    let mut keys = Vec::new();
    let mut run = start;
    for i in 0..count {
        keys.push((run, i as f32));
        run += step;
    }
    keys.push((run, (count - 1) as f32));
    Some(LegacyFloatKeys { keys, range_start: start, range_end: run })
}

/// 名前配列を持つコントローラの初期状態。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FlipControllerInit {
    /// 名前配列の初期容量。
    pub names_capacity: usize,
    /// アクティブ数（初期値は0）。
    pub active: i32,
    /// 配列長（初期値は0）。
    pub array_length: i32,
    /// フラグ（初期値は0）。
    pub flags: i32,
}

/// 名前配列を容量1で構築し、残りを0で初期化する。
pub fn construct_flip_controller() -> FlipControllerInit {
    FlipControllerInit { names_capacity: 1, active: 0, array_length: 0, flags: 0 }
}

/// 参照カウンタ付きテクスチャ配列。
#[derive(Clone, Debug, Default)]
pub struct TextureRefArray {
    /// スロット列。
    pub slots: Vec<Option<Rc<SharedTexture>>>,
    /// 容量の増分。
    pub grow_step: usize,
}

impl TextureRefArray {
    /// 添字位置へテクスチャを設定する。
    ///
    /// 順序: 容量が不足すれば添字+1まで伸ばす → 新しい参照を増やす →
    /// 長さが不足すれば増分ぶん伸ばす → 格納する → 新しい参照を減らす
    /// （格納で保持されるぶんと相殺される）。
    pub fn set_texture(&mut self, index: usize, texture: Option<Rc<SharedTexture>>) {
        if self.slots.len() <= index {
            self.slots.resize(index + 1, None);
        }
        if let Some(tex) = &texture {
            tex.add_ref();
        }
        if index >= self.slots.len() {
            let target = index + self.grow_step.max(1);
            self.slots.resize(target, None);
        }
        self.slots[index] = texture.clone();
        if let Some(tex) = &texture {
            tex.release();
        }
    }
    /// 添字位置のテクスチャを得る。
    pub fn get_texture(&self, index: usize) -> Option<Rc<SharedTexture>> {
        self.slots.get(index).cloned().flatten()
    }
}

/// コピー元コントローラの表現。
#[derive(Clone, Debug, Default)]
pub struct FlipCopySource {
    /// そのままコピーされる整数フィールド。
    pub field_4c: i32,
    /// テクスチャ配列。
    pub textures: TextureRefArray,
}

/// メンバデータをコピーする。整数フィールドを写し、各テクスチャを順に設定先へ設定する。
pub fn copy_flip_member_data(source: &FlipCopySource, dest_field_4c: &mut i32, dest: &mut TextureRefArray) {
    *dest_field_4c = source.field_4c;
    for i in 0..source.textures.slots.len() {
        let entry = source.textures.get_texture(i);
        dest.set_texture(i, entry);
    }
}

/// スワップリスト読み込みの対象外なら何もしない。
///
/// フラグが立っている場合だけ、読み込み個数ぶんリストを伸ばし、
/// 取得したテクスチャを参照増減で挟んで順に格納する。
pub fn load_texture_swap_list(flag: bool, loaded: Vec<Option<Rc<SharedTexture>>>, list: &mut TextureRefArray) {
    if !flag {
        return;
    }
    for (i, tex) in loaded.into_iter().enumerate() {
        if let Some(t) = &tex {
            t.add_ref();
        }
        list.set_texture(i, tex.clone());
        if let Some(t) = &tex {
            t.release();
        }
    }
}

/// フリップコントローラを生成し、コピー処理を適用する殻。
///
/// 割当が失敗した場合は空のままコピーシームへ渡し、成功した場合は
/// 構築してからコピーシームへ渡す。
pub fn create_flip_controller_shell(
    allocate: &mut dyn FnMut() -> Option<FlipControllerInit>,
    copy: &mut dyn FnMut(Option<&mut FlipControllerInit>),
) -> Option<FlipControllerInit> {
    let mut object = allocate();
    match object.as_mut() {
        Some(obj) => copy(Some(obj)),
        None => copy(None),
    }
    object
}

#[cfg(test)]
#[path = "b049_flip_controller_tests.rs"]
mod tests;
