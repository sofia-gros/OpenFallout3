//! Gamebryo `NiControllerSequence` のランタイム実装。
//!
//! KF シーケンス 1 本分の再生状態（アクティベーション状態機械、イーズイン／
//! イーズアウト、クロスフェード、タイムシンク相手シーケンスとのモーフ時間
//! 変換、テキストキー照合、制御ブロック配列と ID タグ、ストリーム保存／
//! 読込／登録、クローン処理）を原典の要素単位で再現する。
//!
//! 参照元: `src/gamebryo2.2/corelibs/nianimation/nicontrollersequence.cpp`
//! （Fallout3.exe v1.7.0.3 のバイト一致再構築ソース）。

use std::any::Any;
use std::cell::{Cell, RefCell};
use std::rc::Rc;
use std::sync::atomic::{AtomicU64, Ordering};

/// 原典の負の無限大センチネル (-FLT_MAX)。「未設定」を表す時刻フィールドの初期値。
pub const NEGATIVE_FLT_MAX: f32 = -3.402823466e+38;

/// 原典の正の無限大センチネル (+FLT_MAX)。最初のキー時刻フィールドの初期値。
pub const POSITIVE_FLT_MAX: f32 = 3.402823466e+38;

/// 原典の既定移行時間（約 0.0001 秒）。移行ヘルパへ 0 以下の時間が渡された
/// 場合に使われる既定値。原典の静的定数のビットパターンのまま表す。
pub const DEFAULT_TRANSITION_DURATION: f32 = f32::from_bits(0x38D1B717);

/// モーフ用テキストキーの接頭辞。バイナリ実測で "m:"（長さ 2）。
pub const MORPH_TEXT_KEY_PREFIX: &str = "m:";

/// 制御対象タイプ名がトランスフォーム系コントローラかどうかを判定する際の
/// パターン（2 文字目 'T'、7 文字目 'f'）に一致する代表名。
pub const TRANSFORM_CONTROLLER_TYPE: &str = "NiTransformController";

/// トレッド変換コントローラのタイプ名（バイナリ実測）。
pub const TREAD_CONTROLLER_TYPE: &str = "BSTreadTransfController";

/// 対象が見つからない場合のインデックス値。
pub const INVALID_TARGET_INDEX: u16 = u16::MAX;

/// アニメーション状態。
pub mod animation_state {
    /// 非アクティブ。
    pub const INACTIVE: i32 = 0;
    /// アクティブ（通常再生）。
    pub const ACTIVE: i32 = 1;
    /// イーズイン中。
    pub const EASE_IN: i32 = 2;
    /// イーズアウト中。
    pub const EASE_OUT: i32 = 3;
    /// トランジション先として減衰中。
    pub const TRANSITION_OUT: i32 = 4;
    /// トランジション元として増加中。
    pub const TRANSITION_IN: i32 = 5;
    /// クロスフェード元（相手の完了待ち）。
    pub const CROSS_FADE_SOURCE: i32 = 6;
}

/// オブジェクトへ一意な ID を割り当てる（原典のポインタ同一性の代替）。
fn next_object_id() -> u64 {
    static COUNTER: AtomicU64 = AtomicU64::new(1);
    COUNTER.fetch_add(1, Ordering::Relaxed)
}

/// 参照カウント付きオブジェクトの共通振る舞い。
///
/// 原典の NiObject 系（カウンタが 0 になったら自身を破棄する）を再現する。
pub trait RefCounted: Any {
    /// 参照カウンタへのアクセス。
    fn ref_count_cell(&self) -> &Cell<i32>;
    /// オブジェクト ID（ポインタ同一性の代替）。
    fn object_id(&self) -> u64;
    /// カウンタが 0 になったときの破棄処理。
    fn destroy(&self);
    /// 参照を 1 つ増やす。
    fn add_ref(&self) {
        self.ref_count_cell().set(self.ref_count_cell().get() + 1);
    }
    /// 参照を 1 つ減らし、0 になったら破棄する。破棄したら true。
    fn release_ref(&self) -> bool {
        let count = self.ref_count_cell().get() - 1;
        self.ref_count_cell().set(count);
        if count == 0 {
            self.destroy();
            true
        } else {
            false
        }
    }
    /// 内容同一性（原典の IsSameAs）。既定はオブジェクト ID の一致。
    fn is_same_as(&self, other: &dyn RefCounted) -> bool {
        self.object_id() == other.object_id()
    }
    /// Any としての参照（ダウンキャスト用）。
    fn as_any(&self) -> &dyn Any where Self: Sized {
        self
    }
    /// クローン処理のフック（原典の ProcessClone 呼び出し点）。
    fn process_clone(&self, _context: &dyn CloneContext) {}
}

/// 原典のスマートポインタ代入規則: 旧対象と新対象が異なれば旧対象を解放し、
/// 新対象を保持する。
pub fn assign_ref<T: RefCounted>(slot: &mut Option<Rc<T>>, new_value: Option<Rc<T>>) {
    let old = slot.take();
    if old.as_ref().map(|o| o.object_id()) != new_value.as_ref().map(|n| n.object_id()) {
        if let Some(old_obj) = &old {
            old_obj.release_ref();
        }
        *slot = new_value;
        if let Some(new_obj) = &*slot {
            new_obj.add_ref();
        }
    } else {
        *slot = old;
    }
}

/// 汎用の参照カウント付きオブジェクト（オーナー、蓄積ルート、ストリーム上の
/// 任意オブジェクトなど、本ファイル外の型の受け皿）。
#[derive(Debug)]
pub struct GenericObject {
    ref_count: Cell<i32>,
    destroyed: Cell<bool>,
    object_id: u64,
}

impl GenericObject {
    /// 新規作成（参照カウンタ 1）。
    pub fn new() -> Rc<Self> {
        Rc::new(Self {
            ref_count: Cell::new(1),
            destroyed: Cell::new(false),
            object_id: next_object_id(),
        })
    }
    /// 破棄済みかどうか。
    pub fn is_destroyed(&self) -> bool {
        self.destroyed.get()
    }
}

impl RefCounted for GenericObject {
    fn ref_count_cell(&self) -> &Cell<i32> {
        &self.ref_count
    }
    fn object_id(&self) -> u64 {
        self.object_id
    }
    fn destroy(&self) {
        self.destroyed.set(true);
    }
}

/// 補間器オブジェクト（制御ブロックの補間器スロットが指す対象）。
#[derive(Debug)]
pub struct InterpolatorObject {
    ref_count: Cell<i32>,
    destroyed: Cell<bool>,
    object_id: u64,
    /// 内容同一性のキー（複製元と複製先で共有される）。
    pub content_key: u64,
}

impl InterpolatorObject {
    /// 新規作成（参照カウンタ 1）。
    pub fn new() -> Rc<Self> {
        let id = next_object_id();
        Rc::new(Self {
            ref_count: Cell::new(1),
            destroyed: Cell::new(false),
            object_id: id,
            content_key: id,
        })
    }
    /// 破棄済みかどうか。
    pub fn is_destroyed(&self) -> bool {
        self.destroyed.get()
    }
}

impl RefCounted for InterpolatorObject {
    fn ref_count_cell(&self) -> &Cell<i32> {
        &self.ref_count
    }
    fn object_id(&self) -> u64 {
        self.object_id
    }
    fn destroy(&self) {
        self.destroyed.set(true);
    }
    fn is_same_as(&self, other: &dyn RefCounted) -> bool {
        if let Some(other) = (other as &dyn Any).downcast_ref::<InterpolatorObject>() {
            self.content_key == other.content_key
        } else {
            false
        }
    }
}

/// コントローラオブジェクト。時刻フィールド、タイプ名、補間器ターゲット表を持つ。
#[derive(Debug)]
pub struct ControllerObject {
    ref_count: Cell<i32>,
    destroyed: Cell<bool>,
    object_id: u64,
    /// 内容同一性のキー。
    pub content_key: u64,
    /// コントローラの現在時刻（原典の +0x10 フィールド）。
    pub time: Cell<f32>,
    /// コントローラタイプ名。
    pub type_name: String,
    /// コントローラ ID（無い場合もある）。
    pub controller_id: Option<String>,
    /// ターゲットごとの (補間器 ID 名, 補間器) 一覧。
    pub targets: Vec<(String, Rc<InterpolatorObject>)>,
    /// ターゲットごとの ID タグ（対象検索用）。
    pub target_tags: Vec<SequenceIdTag>,
}

impl ControllerObject {
    /// 新規作成（参照カウンタ 1）。
    pub fn new(type_name: impl Into<String>) -> Rc<Self> {
        let id = next_object_id();
        Rc::new(Self {
            ref_count: Cell::new(1),
            destroyed: Cell::new(false),
            object_id: id,
            content_key: id,
            time: Cell::new(0.0),
            type_name: type_name.into(),
            controller_id: None,
            targets: Vec::new(),
            target_tags: Vec::new(),
        })
    }
    /// 破棄済みかどうか。
    pub fn is_destroyed(&self) -> bool {
        self.destroyed.get()
    }
    /// ID タグに一致するターゲットのインデックス。無ければ INVALID_TARGET_INDEX。
    pub fn target_index_for_tag(&self, tag: &SequenceIdTag) -> u16 {
        for (index, candidate) in self.target_tags.iter().enumerate() {
            if candidate == tag {
                return index as u16;
            }
        }
        INVALID_TARGET_INDEX
    }
    /// インデックス位置の補間器。
    pub fn interpolator_at(&self, index: u16) -> Option<Rc<InterpolatorObject>> {
        self.targets.get(index as usize).map(|(_, interp)| interp.clone())
    }
}

impl RefCounted for ControllerObject {
    fn ref_count_cell(&self) -> &Cell<i32> {
        &self.ref_count
    }
    fn object_id(&self) -> u64 {
        self.object_id
    }
    fn destroy(&self) {
        self.destroyed.set(true);
    }
    fn is_same_as(&self, other: &dyn RefCounted) -> bool {
        if let Some(other) = (other as &dyn Any).downcast_ref::<ControllerObject>() {
            self.content_key == other.content_key
        } else {
            false
        }
    }
}

/// ブレンド補間器への登録記録。
#[derive(Clone, Debug)]
pub struct BlendRegistration {
    /// 登録された補間器のオブジェクト ID。
    pub interpolator_id: u64,
    /// 登録時のウェイト。
    pub weight: f32,
    /// 登録時の優先度。
    pub priority: u32,
    /// 登録時の第 4 引数（原典は 1.0 固定で渡す）。
    pub extra: f32,
}

/// ブレンド補間器オブジェクト。補間器の登録と更新呼び出しを記録する。
#[derive(Debug)]
pub struct BlendInterpolatorObject {
    ref_count: Cell<i32>,
    destroyed: Cell<bool>,
    object_id: u64,
    /// 登録済み補間器の一覧（インデックス = ブレンドインデックス）。
    pub registrations: RefCell<Vec<BlendRegistration>>,
    /// 更新呼び出しの記録 (時刻, ウェイト, イーズ)。
    pub updates: RefCell<Vec<(f32, f32, f32)>>,
}

impl BlendInterpolatorObject {
    /// 新規作成（参照カウンタ 1）。
    pub fn new() -> Rc<Self> {
        Rc::new(Self {
            ref_count: Cell::new(1),
            destroyed: Cell::new(false),
            object_id: next_object_id(),
            registrations: RefCell::new(Vec::new()),
            updates: RefCell::new(Vec::new()),
        })
    }
    /// 破棄済みかどうか。
    pub fn is_destroyed(&self) -> bool {
        self.destroyed.get()
    }
    /// 補間器を登録し、割り当てられたブレンドインデックスを返す。
    pub fn add_interpolator(
        &self,
        interpolator: &InterpolatorObject,
        weight: f32,
        priority: u32,
        extra: f32,
    ) -> u8 {
        let mut registrations = self.registrations.borrow_mut();
        let index = registrations.len() as u8;
        registrations.push(BlendRegistration {
            interpolator_id: interpolator.object_id(),
            weight,
            priority,
            extra,
        });
        index
    }
    /// ブレンド補間器の更新。
    pub fn update(&self, time: f32, weight: f32, ease: f32) {
        self.updates.borrow_mut().push((time, weight, ease));
    }
}

impl RefCounted for BlendInterpolatorObject {
    fn ref_count_cell(&self) -> &Cell<i32> {
        &self.ref_count
    }
    fn object_id(&self) -> u64 {
        self.object_id
    }
    fn destroy(&self) {
        self.destroyed.set(true);
    }
}

/// テキストキー 1 件（時刻とテキスト）。
#[derive(Clone, Debug, PartialEq)]
pub struct TextKey {
    /// キー時刻。
    pub time: f32,
    /// キーのテキスト。
    pub text: String,
}

/// テキストキー集合（原典の NiTextKeyExtraData）。
#[derive(Debug)]
pub struct TextKeyData {
    ref_count: Cell<i32>,
    destroyed: Cell<bool>,
    object_id: u64,
    /// キー一覧（時刻順）。
    pub keys: Vec<TextKey>,
}

impl TextKeyData {
    /// 新規作成（参照カウンタ 1）。
    pub fn new(keys: Vec<TextKey>) -> Rc<Self> {
        Rc::new(Self {
            ref_count: Cell::new(1),
            destroyed: Cell::new(false),
            object_id: next_object_id(),
            keys,
        })
    }
    /// 破棄済みかどうか。
    pub fn is_destroyed(&self) -> bool {
        self.destroyed.get()
    }
    /// 内容が等しいかどうか（原典のテキストキーデータ等価判定）。
    pub fn content_equals(&self, other: &TextKeyData) -> bool {
        self.keys == other.keys
    }
}

impl RefCounted for TextKeyData {
    fn ref_count_cell(&self) -> &Cell<i32> {
        &self.ref_count
    }
    fn object_id(&self) -> u64 {
        self.object_id
    }
    fn destroy(&self) {
        self.destroyed.set(true);
    }
}

/// アニメーションノート 1 件（原典の BSAnimNote）。
#[derive(Debug)]
pub struct AnimNote {
    ref_count: Cell<i32>,
    destroyed: Cell<bool>,
    object_id: u64,
    /// ノートの発火時刻（シーケンス内時間）。
    pub time: f32,
}

impl AnimNote {
    /// 新規作成（参照カウンタ 1）。
    pub fn new(time: f32) -> Rc<Self> {
        Rc::new(Self {
            ref_count: Cell::new(1),
            destroyed: Cell::new(false),
            object_id: next_object_id(),
            time,
        })
    }
    /// 破棄済みかどうか。
    pub fn is_destroyed(&self) -> bool {
        self.destroyed.get()
    }
}

impl RefCounted for AnimNote {
    fn ref_count_cell(&self) -> &Cell<i32> {
        &self.ref_count
    }
    fn object_id(&self) -> u64 {
        self.object_id
    }
    fn destroy(&self) {
        self.destroyed.set(true);
    }
}

/// 制御ブロックの ID タグ（対象オブジェクト名、プロパティ種別、コントローラ
/// 種別、コントローラ ID、補間器 ID の 5 つの固定文字列）。
#[derive(Clone, Debug, Default, Eq)]
pub struct SequenceIdTag {
    /// 対象オブジェクト名。
    pub av_object_name: String,
    /// プロパティ種別。
    pub property_type: String,
    /// コントローラ種別。
    pub controller_type: String,
    /// コントローラ ID。
    pub controller_id: String,
    /// 補間器 ID。
    pub interpolator_id: String,
    /// パレット読込待ちのオフセット（パレット経由で読まれた場合のみ）。
    pub pending_palette_offsets: Option<[i32; 5]>,
}

/// 等価判定は 5 つの文字列だけで行う（パレット待ちオフセットは対象外）。
impl PartialEq for SequenceIdTag {
    fn eq(&self, other: &Self) -> bool {
        self.av_object_name == other.av_object_name
            && self.property_type == other.property_type
            && self.controller_type == other.controller_type
            && self.controller_id == other.controller_id
            && self.interpolator_id == other.interpolator_id
    }
}

impl SequenceIdTag {
    /// 5 つの文字列から ID タグを構築する（原典のコンストラクタ: 全フィールドを
    /// 空にしてから順に代入する）。
    pub fn new(
        av_object_name: impl Into<String>,
        property_type: impl Into<String>,
        controller_type: impl Into<String>,
        controller_id: impl Into<String>,
        interpolator_id: impl Into<String>,
    ) -> Self {
        let mut tag = Self::default();
        tag.av_object_name = av_object_name.into();
        tag.property_type = property_type.into();
        tag.controller_type = controller_type.into();
        tag.controller_id = controller_id.into();
        tag.interpolator_id = interpolator_id.into();
        tag
    }

    /// 5 つの文字列をまとめて代入する（原典の文字列グループ代入）。
    pub fn assign_group(&mut self, other: &SequenceIdTag) {
        self.av_object_name = other.av_object_name.clone();
        self.property_type = other.property_type.clone();
        self.controller_type = other.controller_type.clone();
        self.controller_id = other.controller_id.clone();
        self.interpolator_id = other.interpolator_id.clone();
    }

    /// 5 つの文字列をすべて解放する（原典は末尾から先頭へ逆順に解放する）。
    pub fn release_strings(&mut self) {
        self.interpolator_id = String::new();
        self.controller_id = String::new();
        self.controller_type = String::new();
        self.property_type = String::new();
        self.av_object_name = String::new();
    }

    /// ストリームから ID タグを読む。NIF バージョンで 3 形式に分かれる:
    /// - 0x0A010071 未満: 固定文字列を 5 つ直接読む。
    /// - 0x14010001 未満: パレットへのリンク ID を読み、続く 5 つのオフセットを
    ///   保持する（解決は `load_from_palette` で行う）。リンク ID は
    ///   `palette_link` へ書き戻される。
    /// - それ以降: 文字列テーブルのエントリを 5 つ読む。
    pub fn read_from_stream(
        &mut self,
        stream: &mut dyn SequenceStreamReader,
        palette_link: &mut u32,
    ) {
        let version = stream.nif_version();
        if version < 0x0A01_0071 {
            self.av_object_name = stream.read_fixed_string();
            self.property_type = stream.read_fixed_string();
            self.controller_type = stream.read_fixed_string();
            self.controller_id = stream.read_fixed_string();
            self.interpolator_id = stream.read_fixed_string();
        } else if version < 0x1401_0001 {
            *palette_link = stream.read_link_id();
            let mut offsets = [0i32; 5];
            for offset in offsets.iter_mut() {
                *offset = stream.read_u32() as i32;
            }
            self.pending_palette_offsets = Some(offsets);
        } else {
            self.av_object_name = stream.read_string_table_entry();
            self.property_type = stream.read_string_table_entry();
            self.controller_type = stream.read_string_table_entry();
            self.controller_id = stream.read_string_table_entry();
            self.interpolator_id = stream.read_string_table_entry();
        }
    }

    /// パレット文字列からオフセットを解決する。全フィールドを一旦空にしてから、
    /// オフセットが -1 でないものだけをパレット内文字列で置き換える。
    pub fn load_from_palette(&mut self, palette: &str) {
        let offsets = self.pending_palette_offsets.take().unwrap_or([-1; 5]);
        self.av_object_name = String::new();
        self.property_type = String::new();
        self.controller_type = String::new();
        self.controller_id = String::new();
        self.interpolator_id = String::new();
        let resolve = |offset: i32| -> String {
            if offset == -1 {
                String::new()
            } else {
                let start = offset as usize;
                let rest = &palette[start.min(palette.len())..];
                match rest.find('\0') {
                    Some(end) => rest[..end].to_string(),
                    None => rest.to_string(),
                }
            }
        };
        self.av_object_name = resolve(offsets[0]);
        self.property_type = resolve(offsets[1]);
        self.controller_type = resolve(offsets[2]);
        self.controller_id = resolve(offsets[3]);
        self.interpolator_id = resolve(offsets[4]);
    }
}

/// シーケンスの名前文字列 5 点セット（名前、親名、ソース名、対象名、
/// コントローラ名）をまとめてリセットする対象。
#[derive(Clone, Debug, Default)]
pub struct SequenceNameSet {
    /// シーケンス名。
    pub name: String,
    /// 親名。
    pub parent_name: String,
    /// ソース名。
    pub source_name: String,
    /// 対象名。
    pub target_name: String,
    /// コントローラ名。
    pub controller_name: String,
}

impl SequenceNameSet {
    /// 全文字列を空文字列へ差し替える。空でない文字列は順に解放される。
    pub fn reset_strings(&mut self) {
        self.name = String::new();
        self.parent_name = String::new();
        self.source_name = String::new();
        self.target_name = String::new();
        self.controller_name = String::new();
    }
}

/// 参照ポインタ配列（原典の参照スタブ配列）。要素数と非空要素数を保持する。
#[derive(Default)]
pub struct RefPointerArray {
    /// 要素（None は空きスロット）。
    pub entries: Vec<Option<Rc<GenericObject>>>,
    /// 有効要素数（原典の容量カウンタ）。
    pub capacity: u16,
    /// 非空要素数。
    pub nonempty_count: u16,
}

impl RefPointerArray {
    /// 指定インデックスへ要素を設定する。容量を超える場合は容量を拡張し、
    /// 非空要素数を原典の規則で増減させる。旧要素は解放され、新要素は保持される。
    pub fn set_entry(&mut self, index: usize, new_entry: &Option<Rc<GenericObject>>) {
        let new_is_empty = new_entry.is_none();
        if index >= self.capacity as usize {
            self.capacity = (index + 1) as u16;
            if !new_is_empty {
                self.nonempty_count += 1;
            }
        } else if !new_is_empty {
            if self.entries.get(index).map(|e| e.is_none()).unwrap_or(true) {
                self.nonempty_count += 1;
            }
        } else if !self.entries.get(index).map(|e| e.is_none()).unwrap_or(true) {
            self.nonempty_count -= 1;
        }
        if self.entries.len() <= index {
            self.entries.resize(index + 1, None);
        }
        let slot = &mut self.entries[index];
        let old = slot.take();
        if old.as_ref().map(|o| o.object_id()) != new_entry.as_ref().map(|n| n.object_id()) {
            if let Some(old_obj) = &old {
                old_obj.release_ref();
            }
            *slot = new_entry.clone();
            if let Some(new_obj) = &*slot {
                new_obj.add_ref();
            }
        } else {
            *slot = old;
        }
    }

    /// 全要素を解放する（原典の配列破棄: 末尾から先頭へ逆順）。
    pub fn release_all(&mut self) {
        for index in (0..self.entries.len()).rev() {
            if let Some(entry) = self.entries[index].take() {
                entry.release_ref();
            }
        }
        self.nonempty_count = 0;
    }
}

/// 参照オブジェクト配列の保持者（原典の配列保持シェルの破棄処理）。
#[derive(Default)]
pub struct RefArrayHolder {
    /// 保持する配列。
    pub array: Option<RefPointerArray>,
}

impl RefArrayHolder {
    /// 配列を解放する。`delete_self` が真なら保持者自体も破棄対象になる
    /// （Rust では所有権のドロップがそれに相当する）。
    pub fn destroy(&mut self, _delete_self: bool) {
        if let Some(array) = &mut self.array {
            array.release_all();
        }
        self.array = None;
    }
}

/// シーケンス型の RTTI 名テーブルへのアクセス（原典の名前アクセサ）。
pub fn sequence_rtti_names() -> &'static [&'static str] {
    &["NiControllerSequence"]
}

/// ストリーム読込の抽象（ID タグ読込用）。
pub trait SequenceStreamReader {
    /// NIF バージョン。
    fn nif_version(&self) -> u32;
    /// 固定文字列を 1 つ読む。
    fn read_fixed_string(&mut self) -> String;
    /// リンク ID を 1 つ読む。
    fn read_link_id(&mut self) -> u32;
    /// u32 を 1 つ読む。
    fn read_u32(&mut self) -> u32;
    /// 文字列テーブルエントリを 1 つ読む。
    fn read_string_table_entry(&mut self) -> String;
}

/// バイト列出力の抽象。
pub trait BinaryByteSink {
    /// バイト列を書き出す。
    fn write_bytes(&mut self, bytes: &[u8]);
}

/// ストリーム保存の抽象（シーケンス保存用）。
pub trait SequenceStreamWriter {
    /// オブジェクト自体をストリームへリンクする（保存の先頭処理）。
    fn link_object(&mut self);
    /// 参照オブジェクトのリンク ID を保存する（None は無効リンク）。
    fn save_link_id(&mut self, object_id: Option<u64>);
    /// 文字列をシリアライズする。
    fn serialize_string(&mut self, value: &str);
    /// 固定幅データを書き出す。
    fn write_value(&mut self, bytes: &[u8]);
}

/// ストリーム登録の抽象（RegisterStreamables 用）。
pub trait StreamableRegistrar {
    /// オブジェクトを登録する。失敗したら false。
    fn register_object(&mut self, object_id: u64) -> bool;
    /// 文字列を登録する。
    fn register_string(&mut self, value: &str);
}

/// ストリームリンク元（LinkObject 用）: バージョンと種別を持ち、オブジェクトを
/// 順に供給する。
pub trait StreamLinkSource {
    /// ストリームのバージョン。
    fn version(&self) -> u32;
    /// ストリーム種別値。
    fn stream_type(&self) -> u32;
    /// 次のテキストキーデータを読む。
    fn read_text_keys(&mut self) -> Option<Rc<TextKeyData>>;
    /// 次のコントローラを読む。
    fn read_controller(&mut self) -> Option<Rc<ControllerObject>>;
    /// 次の汎用オブジェクトを読む。
    fn read_generic(&mut self) -> Option<Rc<GenericObject>>;
    /// 次のアニメーションノートを読む。
    fn read_note(&mut self) -> Option<Rc<AnimNote>>;
}

/// クローン処理の文脈（原典の NiCloningProcess）。
pub trait CloneContext {
    /// オブジェクトのクローン処理を進める。
    fn process_object(&self, object: &dyn RefCounted);
    /// 元オブジェクト ID に対応する複製オブジェクトを探す。
    fn find_clone_object(&self, object_id: u64) -> Option<Rc<dyn Any>>;
    /// 元シーケンス ID に対応する複製シーケンスを探す。
    fn find_clone_sequence(&self, sequence_id: u64) -> Option<SequenceRef>;
    /// シーケンス基底部のクローン処理を進める。
    fn process_sequence_base(&self, sequence: &ControllerSequence);
}

/// シーケンスのオーナー（コントローラマネージャ）の抽象。
pub trait SequenceOwner {
    /// アクティブになったシーケンスを再生中一覧へ加える。
    fn add_active_sequence(&self, sequence_id: u64);
    /// アニメーションノートを発火させる。
    fn dispatch_anim_note(&self, note: &AnimNote);
    /// イーズアウト完了時にオーナーへ通知する（値は原典通り 0.0）。
    fn on_ease_out_finished(&self, value: f32);
    /// オーナー同士の等価判定（原典の equal）。
    fn owner_equals(&self, other: &dyn SequenceOwner) -> bool {
        let _ = other;
        false
    }
    /// オーナーのオブジェクト ID。
    fn owner_object_id(&self) -> u64 {
        0
    }
}

/// 制御ブロック 1 件（補間器、コントローラ、ブレンド補間器、ブレンド
/// インデックス、優先度）。
#[derive(Clone)]
pub struct InterpArrayItem {
    /// コントローラ補間器。
    pub controller_interpolator: Option<Rc<InterpolatorObject>>,
    /// コントローラ。
    pub controller: Option<Rc<ControllerObject>>,
    /// ブレンド補間器。
    pub blend_interpolator: Option<Rc<BlendInterpolatorObject>>,
    /// ブレンドインデックス。
    pub blend_index: u8,
    /// 優先度（0xFF は既定優先度を使う印）。
    pub priority: u8,
    /// モーフターゲット名の一覧（トレッド接続用）。
    pub morph_target_names: Vec<String>,
    /// 接続処理で割り当てられたコントローラノード（接続処理専用）。
    pub attached_controller: Option<Rc<dyn AttachNode>>,
}

impl Default for InterpArrayItem {
    fn default() -> Self {
        Self {
            controller_interpolator: None,
            controller: None,
            blend_interpolator: None,
            blend_index: 0,
            priority: 0,
            morph_target_names: Vec::new(),
            attached_controller: None,
        }
    }
}

impl InterpArrayItem {
    /// 項目の等価判定: 補間器とコントローラの内容同一性と、優先度バイトの一致。
    pub fn equals(&self, other: &InterpArrayItem) -> bool {
        let interp_match = match (&self.controller_interpolator, &other.controller_interpolator) {
            (None, None) => true,
            (Some(a), Some(b)) => a.is_same_as(b.as_ref()),
            _ => false,
        };
        if !interp_match {
            return false;
        }
        let controller_match = match (&self.controller, &other.controller) {
            (None, None) => true,
            (Some(a), Some(b)) => a.is_same_as(b.as_ref()),
            _ => false,
        };
        if !controller_match {
            return false;
        }
        self.priority == other.priority
    }

    /// 項目の複製代入: 2 つの参照を付け替え、残りのフィールドをコピーする。
    pub fn assign_from(&mut self, source: &InterpArrayItem) {
        assign_ref(
            &mut self.controller_interpolator,
            source.controller_interpolator.clone(),
        );
        assign_ref(&mut self.controller, source.controller.clone());
        self.blend_interpolator = source.blend_interpolator.clone();
        self.blend_index = source.blend_index;
        self.priority = source.priority;
    }

    /// ストリームから項目を読む。補間器とコントローラのリンクを解決し、
    /// バージョン 0x0A01006F 未満では旧形式の追加フィールドを読み飛ばし、
    /// 残件数がある場合に優先度バイトを読む。
    pub fn load_from_stream(&mut self, stream: &mut dyn ItemStreamSource) {
        let interpolator = stream.read_object_as::<InterpolatorObject>();
        assign_ref(&mut self.controller_interpolator, interpolator);
        let controller = stream.read_object_as::<ControllerObject>();
        assign_ref(&mut self.controller, controller);
        if stream.version() < 0x0A01_006F {
            let _discarded = stream.read_object_as::<GenericObject>();
            let mut old_value = [0u8; 2];
            stream.read_bytes(&mut old_value);
        }
        if stream.remaining_object_count() > 0 {
            let mut flag = [0u8; 1];
            stream.read_bytes(&mut flag);
            self.priority = flag[0];
        }
    }
}

/// 項目ストリームの供給元。
pub trait ItemStreamSource {
    /// ストリームのバージョン。
    fn version(&self) -> u32;
    /// 残りのオブジェクト数。
    fn remaining_object_count(&self) -> usize;
    /// 次のオブジェクトを型なしで読む（型の復元は読み手側で行う）。
    fn read_object(&mut self) -> Option<Rc<dyn Any>>;
    /// バイト列を読む。
    fn read_bytes(&mut self, buffer: &mut [u8]);
}

/// 型付き読み取りの補助トレイト。本体トレイトを dyn 対応に保つため、
/// ジェネリックな読み取りはこちらへ分離する。
pub trait ItemStreamSourceExt: ItemStreamSource {
    /// 次のオブジェクトを指定型として読む。型が合わなければ None。
    fn read_object_as<T: RefCounted>(&mut self) -> Option<Rc<T>> {
        self.read_object()
            .and_then(|object| object.downcast::<T>().ok())
    }
}

impl<S: ItemStreamSource + ?Sized> ItemStreamSourceExt for S {}

/// シーケンス参照（原典の NiPointer<NiControllerSequence> 相当）。
pub type SequenceRef = Rc<RefCell<ControllerSequence>>;

/// NiControllerSequence 本体。
pub struct ControllerSequence {
    ref_count: Cell<i32>,
    destroyed: Cell<bool>,
    object_id: u64,
    /// シーケンス名。
    pub name: String,
    /// 制御ブロック配列。
    pub interp_items: Vec<InterpArrayItem>,
    /// 制御ブロックの ID タグ配列。
    pub id_tags: Vec<SequenceIdTag>,
    /// 配列の増加量。
    pub array_grow_by: u32,
    /// 合成ウェイト。
    pub weight: f32,
    /// テキストキーデータ。
    pub text_keys: Option<Rc<TextKeyData>>,
    /// サイクル種別（0 = ループ、1 = 逆再生、2 = クランプ）。
    pub cycle_type: i32,
    /// 再生周波数。
    pub frequency: f32,
    /// 最初のキー時刻。
    pub first_key_time: f32,
    /// 最後のキー時刻。
    pub last_key_time: f32,
    /// 前回評価した外部時刻（センチネル初期化）。
    pub last_time: Cell<f32>,
    /// 累積時間（ウェイト調整済みの前回時刻として保持され、スケール済み
    /// 時刻の累積に使われる。前回時刻とは別のフィールド）。
    pub accumulated_time: Cell<f32>,
    /// スケール済み時間。
    pub scaled_time: Cell<f32>,
    /// オーナー（コントローラマネージャ）。
    pub owner: Option<Rc<dyn SequenceOwner>>,
    /// アニメーション状態。
    pub state: Cell<i32>,
    /// シーケンスオフセット（センチネル初期化）。
    pub sequence_offset: f32,
    /// 状態開始時刻（センチネル初期化）。
    pub start_time: f32,
    /// 状態終了時刻。
    pub end_time: f32,
    /// 目的地フレーム（センチネル初期化）。
    pub destination_frame: f32,
    /// タイムシンク相手シーケンス。
    pub time_sync_partner: Option<SequenceRef>,
    /// 蓄積ルート名。
    pub accumulation_root_name: String,
    /// 蓄積ルートオブジェクト。
    pub accumulation_root: Option<Rc<GenericObject>>,
    /// アニメーションノート一覧。
    pub anim_notes: Vec<Rc<AnimNote>>,
    /// 再生済みノートのインデックス（-1 = 未再生）。
    pub note_index: Cell<i16>,
    /// クロスフェード先ウェイト（状態遷移用の一時値）。
    pub destination_weight: f32,
}

impl ControllerSequence {
    /// 既定値でシーケンスを構築する。時刻フィールドはセンチネルで初期化される。
    pub fn new(name: impl Into<String>) -> SequenceRef {
        Rc::new(RefCell::new(Self {
            ref_count: Cell::new(1),
            destroyed: Cell::new(false),
            object_id: next_object_id(),
            name: name.into(),
            interp_items: Vec::new(),
            id_tags: Vec::new(),
            array_grow_by: 0,
            weight: 1.0,
            text_keys: None,
            cycle_type: 0,
            frequency: 1.0,
            first_key_time: POSITIVE_FLT_MAX,
            last_key_time: NEGATIVE_FLT_MAX,
            last_time: Cell::new(NEGATIVE_FLT_MAX),
            accumulated_time: Cell::new(NEGATIVE_FLT_MAX),
            scaled_time: Cell::new(NEGATIVE_FLT_MAX),
            owner: None,
            state: Cell::new(animation_state::INACTIVE),
            sequence_offset: NEGATIVE_FLT_MAX,
            start_time: NEGATIVE_FLT_MAX,
            end_time: NEGATIVE_FLT_MAX,
            destination_frame: NEGATIVE_FLT_MAX,
            time_sync_partner: None,
            accumulation_root_name: String::new(),
            accumulation_root: None,
            anim_notes: Vec::new(),
            note_index: Cell::new(-1),
            destination_weight: 0.0,
        }))
    }

    /// シーケンスを生成する（原典の確保＋構築）。
    pub fn create_sequence() -> SequenceRef {
        Self::new("")
    }

    /// 状態を設定する。非アクティブからの遷移ならオーナーの再生中一覧へ加わり、
    /// 「非アクティブだったか」を返す。
    pub fn set_state(&self, new_state: i32) -> bool {
        let was_inactive = self.state.get() == animation_state::INACTIVE;
        self.state.set(new_state);
        if was_inactive {
            if let Some(owner) = &self.owner {
                owner.add_active_sequence(self.object_id);
            }
        }
        was_inactive
    }

    /// スケール済み時間を計算する。累積時間へ周波数×前回からの差分を加え、
    /// ループ種別では範囲内へ折り返す（終端ちょうどの場合は終端を返す）。
    /// `update` が真なら累積時間・前回時刻・スケール済み時間を保存する。
    pub fn compute_scaled_time(&self, time: f32, update: bool) -> f32 {
        let mut accumulated = self.accumulated_time.get();
        let delta;
        if self.last_time.get() == NEGATIVE_FLT_MAX {
            accumulated = 0.0;
            delta = time;
        } else {
            delta = time - self.last_time.get();
        }
        accumulated += self.frequency * delta;
        let mut scaled = accumulated;
        if self.cycle_type == 0 {
            let duration = self.last_key_time - self.first_key_time;
            if duration != 0.0 {
                scaled -= self.first_key_time;
                if scaled == duration {
                    scaled = self.last_key_time;
                } else {
                    // 原典は fmod（剰余演算）を使い、負の結果を duration 加算で補正する。
                    scaled = scaled % duration + self.first_key_time;
                    if scaled < self.first_key_time {
                        scaled += duration;
                    }
                }
            } else {
                scaled = self.first_key_time;
            }
        }
        if scaled > self.last_key_time {
            scaled = self.last_key_time;
        } else if scaled < self.first_key_time {
            scaled = self.first_key_time;
        }
        if update {
            self.accumulated_time.set(accumulated);
            self.last_time.set(time);
            self.scaled_time.set(scaled);
        }
        scaled
    }

    /// テキストキーが一致するかどうか。モーフ接頭辞で始まるキーは対象外とし、
    /// 対象キー同士が相互にすべて含まれ、少なくとも 1 件ずつ存在する場合に真。
    pub fn matches_text_keys(&self, other: &ControllerSequence) -> bool {
        let (keys, other_keys) = match (&self.text_keys, &other.text_keys) {
            (Some(a), Some(b)) => (a, b),
            _ => return false,
        };
        let eligible = |text: &str| !text.starts_with(MORPH_TEXT_KEY_PREFIX);
        let mut found = false;
        for other_key in &other_keys.keys {
            if eligible(&other_key.text) {
                found = true;
                if !keys.keys.iter().any(|k| k.text == other_key.text) {
                    return false;
                }
            }
        }
        if !found {
            return false;
        }
        let mut found = false;
        for key in &keys.keys {
            if eligible(&key.text) {
                found = true;
                if !other_keys.keys.iter().any(|k| k.text == key.text) {
                    return false;
                }
            }
        }
        if !found {
            return false;
        }
        true
    }

    /// 相手のタイムシンク連鎖に自身が含まれていないかどうか。
    pub fn is_not_in_time_sync_chain(&self, start: &ControllerSequence) -> bool {
        let mut next = start.time_sync_partner.clone();
        if next.is_none() {
            return true;
        }
        while let Some(partner) = next {
            if partner.borrow().object_id == self.object_id {
                return false;
            }
            next = partner.borrow().time_sync_partner.clone();
        }
        true
    }

    /// 相手とタイムシンク可能かどうか（連鎖に自身がおらず、テキストキーが一致）。
    pub fn can_sync_with_sequence(&self, other: &ControllerSequence) -> bool {
        if let Some(linked) = &other.time_sync_partner {
            if linked.borrow().object_id == self.object_id {
                return false;
            }
            if !self.is_not_in_time_sync_chain(&linked.borrow()) {
                return false;
            }
        }
        self.matches_text_keys(other)
    }

    /// タイムシンク相手を設定する。
    pub fn set_time_sync_sequence(&mut self, partner: &SequenceRef) -> bool {
        self.time_sync_partner = Some(partner.clone());
        true
    }

    /// 各制御ブロックの補間器をブレンド補間器へ登録し、ブレンドインデックスを
    /// 得る。優先度バイトが 0xFF の項目には既定優先度を使う。
    pub fn attach_interpolators(&mut self, default_priority: u8) {
        let weight = self.weight;
        for item in self.interp_items.iter_mut() {
            if let (Some(interpolator), Some(blend)) =
                (&item.controller_interpolator, &item.blend_interpolator)
            {
                let priority = if item.priority == 0xFF {
                    default_priority as u32
                } else {
                    item.priority as u32
                };
                item.blend_index = blend.add_interpolator(interpolator, weight, priority, 1.0);
            }
        }
    }

    /// ブレンド補間器から各補間器を外す（イーズアウト完了時の後始末）。
    pub fn detach_blend_interpolators(&mut self) {
        for item in self.interp_items.iter_mut() {
            item.blend_interpolator = None;
        }
    }

    /// シーケンス時刻を設定する。必要なら各コントローラの時刻も設定する
    /// （トランスフォーム系タイプのコントローラは対象外）。オフセットには
    /// 時刻＋最初のキー時刻が入る。
    pub fn set_sequence_time(&mut self, time: f32, set_controller_times: bool) {
        let current_time = time + self.first_key_time;
        if set_controller_times {
            for (index, item) in self.interp_items.iter().enumerate() {
                if let Some(controller) = &item.controller {
                    let controller_type = &self.id_tags[index].controller_type;
                    if !controller_type.is_empty() {
                        let bytes = controller_type.as_bytes();
                        let is_transform =
                            bytes.len() > 7 && bytes[2] == b'T' && bytes[7] == b'f';
                        if !is_transform {
                            controller.time.set(time);
                        }
                    }
                }
            }
        }
        self.sequence_offset = current_time;
    }

    /// 制御ブロックをすべて解放する。アクティブなら先に無効化し、各項目の
    /// コントローラを解放してブレンド補間器への参照を消す。
    pub fn release_items(&mut self) {
        if self.state.get() != animation_state::INACTIVE {
            self.deactivate(0.0, false);
        }
        for item in self.interp_items.iter_mut() {
            if let Some(controller) = item.controller.take() {
                controller.release_ref();
            }
            item.blend_interpolator = None;
        }
    }

    /// イーズアウトを開始／完了する（原典の Deactivate 本体）。
    ///
    /// アクティブでなければ false。時間が正ならイーズアウト状態へ移る。
    /// 時間が 0 以下ならオフセットを再計算し、状態を非アクティブへ戻して
    /// タイムシンク相手を切り、ブレンド登録を外す。
    pub fn deactivate(&mut self, ease_out_time: f32, transition: bool) -> bool {
        if self.state.get() == animation_state::INACTIVE {
            return false;
        }
        if ease_out_time > 0.0 {
            self.start_time = 0.0;
            self.end_time = ease_out_time;
            self.state.set(if transition {
                animation_state::TRANSITION_OUT
            } else {
                animation_state::EASE_OUT
            });
            return true;
        }
        if self.last_time.get() != NEGATIVE_FLT_MAX {
            self.sequence_offset = self.accumulated_time.get() / self.frequency
                - self.last_time.get()
                + self.sequence_offset;
        }
        if self.state.get() == animation_state::TRANSITION_IN {
            if let Some(owner) = &self.owner {
                owner.on_ease_out_finished(0.0);
            }
        }
        self.destination_frame = 0.0;
        self.state.set(animation_state::INACTIVE);
        self.time_sync_partner = None;
        self.detach_blend_interpolators();
        true
    }

    /// シーケンスを開始する。既にアクティブなら false。タイムシンク相手が
    /// 指定された場合は相手の相手との整合を確認してから結び付ける。
    pub fn start_sequence(
        &mut self,
        priority: u8,
        start_over: bool,
        weight: f32,
        ease_in_time: f32,
        time_sync_sequence: Option<&SequenceRef>,
        transition: bool,
    ) -> bool {
        if self.state.get() != animation_state::INACTIVE {
            return false;
        }
        self.time_sync_partner = None;
        if let Some(partner) = time_sync_sequence {
            if let Some(partners_partner) = partner.borrow().time_sync_partner.clone() {
                if partners_partner.borrow().object_id == self.object_id
                    || !self.can_sync_with_sequence(&partners_partner.borrow())
                {
                    return false;
                }
            }
            if self.set_time_sync_sequence(partner) {
                self.time_sync_partner = Some(partner.clone());
            } else {
                return false;
            }
        }
        self.weight = weight;
        self.attach_interpolators(priority);
        if ease_in_time > 0.0 {
            if transition {
                self.set_state(animation_state::TRANSITION_IN);
            } else {
                self.set_state(animation_state::EASE_IN);
            }
            self.start_time = NEGATIVE_FLT_MAX;
            self.end_time = ease_in_time;
        } else {
            self.set_state(animation_state::ACTIVE);
            self.start_time = 0.0;
        }
        if start_over {
            self.sequence_offset = NEGATIVE_FLT_MAX;
        }
        self.last_time.set(NEGATIVE_FLT_MAX);
        true
    }

    /// 別シーケンスへクロスフェードする。自身をトランジション付きで無効化し、
    /// 自身を相手へのトランジションとして開始し直し、相手を直接アクティブ化
    /// する。自身はクロスフェード元状態になる。相手側ではオフセットと前回
    /// 時刻へセンチネルを書く（累積時間には触れない）。
    pub fn cross_fade_to(
        &mut self,
        destination: &SequenceRef,
        duration: f32,
        priority: i32,
        source_weight: f32,
        destination_weight: f32,
    ) -> bool {
        self.deactivate(0.0, true);
        if self.start_sequence(
            priority as u8,
            false,
            source_weight,
            duration,
            Some(destination),
            true,
        ) && destination.borrow().state.get() == animation_state::INACTIVE
        {
            let mut dest = destination.borrow_mut();
            dest.weight = destination_weight;
            dest.time_sync_partner = None;
            dest.attach_interpolators(priority as u8);
            if duration > 0.0 {
                dest.set_state(animation_state::TRANSITION_IN);
                dest.start_time = NEGATIVE_FLT_MAX;
                dest.end_time = duration;
            } else {
                dest.set_state(animation_state::ACTIVE);
                dest.start_time = 0.0;
            }
            dest.sequence_offset = NEGATIVE_FLT_MAX;
            dest.last_time.set(NEGATIVE_FLT_MAX);
            drop(dest);
            self.set_state(animation_state::CROSS_FADE_SOURCE);
            return true;
        }
        false
    }

    /// 対象シーケンスへの移行を開始する（原典の移行ヘルパ）。
    ///
    /// 自身を即時無効化して通常アクティブ化し、対象を開始させたうえで自身の
    /// イーズアウトを設定し、双方の目的地フレームを割り当てる。
    pub fn transition_to_target(
        &mut self,
        target: &SequenceRef,
        time: f32,
        timeout: f32,
        priority: i32,
        sequence_weight: f32,
        target_weight: f32,
        partner: Option<&SequenceRef>,
    ) -> bool {
        self.deactivate(0.0, true);
        let mut effective_time = time;
        if effective_time <= 0.0 {
            effective_time = DEFAULT_TRANSITION_DURATION;
        }
        if target.borrow().state.get() != animation_state::INACTIVE
            || self.state.get() != animation_state::INACTIVE
        {
            return false;
        }
        self.weight = sequence_weight;
        self.time_sync_partner = None;
        self.attach_interpolators(priority as u8);
        self.set_state(animation_state::ACTIVE);
        self.start_time = 0.0;
        self.last_time.set(NEGATIVE_FLT_MAX);
        if !target.borrow_mut().start_sequence(
            priority as u8,
            false,
            target_weight,
            effective_time,
            partner,
            true,
        ) {
            return false;
        }
        self.deactivate(effective_time, true);
        self.destination_frame = self.scaled_time.get() / self.frequency;
        let target_frequency = target.borrow().frequency;
        target.borrow_mut().destination_frame = timeout / target_frequency;
        true
    }
}

impl ControllerSequence {
    /// 制御ブロック群を更新する（ウェイト、イーズ、スケール済み時刻を渡す）。
    pub fn update_controlled_blocks(&self, weight: f32, ease: f32, time: f32) {
        for item in &self.interp_items {
            if let Some(blend) = &item.blend_interpolator {
                blend.update(time, weight, ease);
            }
        }
    }

    /// シーケンスを進める（原典の Update 本体）。
    ///
    /// 状態機械でイーズ／トランジション係数を求め、タイムシンク相手があれば
    /// モーフ時間へ変換し、制御ブロックを更新して、アニメーションノートを
    /// 時刻順に発火させる。
    pub fn update(&mut self, time: f32, update: bool) {
        if self.state.get() == animation_state::INACTIVE {
            self.note_index.set(-1);
            return;
        }
        if self.sequence_offset == NEGATIVE_FLT_MAX {
            self.sequence_offset = -time;
        }
        if self.start_time == NEGATIVE_FLT_MAX {
            self.start_time = time;
            self.end_time += time;
        }
        let mut ease = 1.0f32;
        let mut transition = 1.0f32;
        let mut current_time = time;
        match self.state.get() {
            2 => {
                if self.end_time > current_time {
                    if self.start_time > current_time {
                        current_time = self.start_time;
                    }
                    ease = (current_time - self.start_time) / (self.end_time - self.start_time);
                } else {
                    self.state.set(animation_state::ACTIVE);
                    self.start_time = 0.0;
                }
            }
            5 => {
                if self.end_time > current_time {
                    if self.start_time > current_time {
                        current_time = self.start_time;
                    }
                    transition =
                        (current_time - self.start_time) / (self.end_time - self.start_time);
                } else {
                    if self.destination_frame != NEGATIVE_FLT_MAX {
                        self.sequence_offset = self.destination_frame - current_time;
                        self.destination_frame = 0.0;
                    }
                    self.state.set(animation_state::ACTIVE);
                    self.start_time = 0.0;
                }
            }
            3 => {
                if self.end_time > current_time {
                    if self.start_time > current_time {
                        current_time = self.start_time;
                    }
                    ease = (self.end_time - current_time) / (self.end_time - self.start_time);
                } else {
                    self.deactivate(0.0, false);
                    return;
                }
            }
            6 => {
                let partner = self.time_sync_partner.clone();
                if let Some(partner) = partner {
                    let mut partner_time = partner
                        .borrow()
                        .get_morphed_time(self, current_time + self.sequence_offset);
                    partner_time /= partner.borrow().frequency;
                    partner.borrow_mut().sequence_offset = partner_time - current_time;
                }
                self.set_state(animation_state::TRANSITION_OUT);
                if self.end_time > current_time {
                    if self.start_time > current_time {
                        current_time = self.start_time;
                    }
                    transition =
                        (self.end_time - current_time) / (self.end_time - self.start_time);
                } else {
                    self.deactivate(0.0, true);
                    return;
                }
            }
            4 => {
                if self.end_time > current_time {
                    if self.start_time > current_time {
                        current_time = self.start_time;
                    }
                    transition =
                        (self.end_time - current_time) / (self.end_time - self.start_time);
                } else {
                    self.deactivate(0.0, true);
                    return;
                }
            }
            1 => {
                self.start_time = self.scaled_time.get();
            }
            _ => {}
        }
        let old_scaled_time = self.scaled_time.get();
        if update {
            let local_time;
            if self.destination_frame != NEGATIVE_FLT_MAX {
                local_time = self.destination_frame;
            } else if let Some(partner) = self.time_sync_partner.clone() {
                let partner_offset = partner.borrow().sequence_offset;
                if partner.borrow().last_time.get() != current_time + partner_offset {
                    partner.borrow_mut().update(current_time, false);
                }
                local_time = self.get_morphed_time(
                    &partner.borrow(),
                    current_time + partner.borrow().sequence_offset,
                ) / self.frequency;
            } else {
                local_time = current_time + self.sequence_offset;
            }
            let scaled = self.compute_scaled_time(local_time, true);
            self.update_controlled_blocks(self.weight * transition, ease, scaled);
            if !self.anim_notes.is_empty() {
                if old_scaled_time > self.scaled_time.get() {
                    self.note_index.set(-1);
                }
                let mut index = self.note_index.get() + 1;
                while index < self.anim_notes.len() as i16 {
                    let note = &self.anim_notes[index as usize];
                    if !(note.time < local_time) {
                        break;
                    }
                    self.note_index.set(index);
                    if let Some(owner) = &self.owner {
                        owner.dispatch_anim_note(note);
                    }
                    index += 1;
                }
            }
        }
    }

    /// タイムシンク相手のモーフキー時刻列を使い、相手のフレーム時刻を自身の
    /// シーケンス内時刻へ変換する。
    ///
    /// 相手のキー列から "m:" 接頭辞キーだけを集め、フレーム時刻を挟む前後の
    /// キーの比率を求め、自身のキー列で同じテキストのキーを探して補間する。
    pub fn get_morphed_time(&self, partner: &ControllerSequence, frame_time: f32) -> f32 {
        let partner_time = partner.compute_scaled_time(frame_time, false);
        let partner_keys = match &partner.text_keys {
            Some(data) => &data.keys,
            None => return partner_time,
        };
        let mut first_key: Option<&TextKey> = None;
        let mut previous_key: Option<&TextKey> = None;
        let mut next_key: Option<&TextKey> = None;
        let mut last_key: Option<&TextKey> = None;
        for key in partner_keys {
            if key.text.starts_with(MORPH_TEXT_KEY_PREFIX) {
                last_key = Some(key);
                if first_key.is_none() {
                    first_key = Some(key);
                }
                if key.time < partner_time {
                    previous_key = Some(key);
                } else if next_key.is_none() {
                    next_key = Some(key);
                }
            }
        }
        let mut has_key_pair = false;
        let ratio;
        match (next_key, previous_key) {
            (Some(next), Some(previous)) => {
                let prior = previous.time;
                ratio = (partner_time - prior) / (next.time - prior);
            }
            (None, Some(previous)) => {
                let prior = previous.time;
                let next_time =
                    partner.last_key_time - partner.first_key_time + first_key.unwrap().time;
                ratio = (partner_time - prior) / (next_time - prior);
                next_key = first_key;
                has_key_pair = true;
            }
            (Some(next), None) => {
                let prior =
                    partner.first_key_time - partner.last_key_time + last_key.unwrap().time;
                ratio = (partner_time - prior) / (next.time - prior);
                previous_key = last_key;
            }
            (None, None) => return partner_time,
        }
        let own_keys = match &self.text_keys {
            Some(data) => &data.keys,
            None => return partner_time,
        };
        let mut found_previous = previous_key.is_none();
        let mut found_next = next_key.is_none();
        let mut match_previous: Option<usize> = None;
        let mut match_next: Option<usize> = None;
        for (index, key) in own_keys.iter().enumerate() {
            if found_previous && found_next {
                break;
            }
            if !found_previous && key.text == previous_key.unwrap().text {
                match_previous = Some(index);
                found_previous = true;
            }
            if !found_next && key.text == next_key.unwrap().text {
                match_next = Some(index);
                found_next = true;
            }
        }
        let duration = self.last_key_time - self.first_key_time;
        let mut next_time = 0.0f32;
        let mut prior_time = 0.0f32;
        if match_previous.is_some() && match_previous == match_next {
            prior_time = own_keys[match_previous.unwrap()].time;
            next_time = own_keys[match_next.unwrap()].time;
            if has_key_pair {
                next_time += duration;
            } else {
                prior_time -= duration;
            }
        } else {
            if let Some(next) = match_next {
                next_time = own_keys[next].time;
            }
            if let Some(previous) = match_previous {
                prior_time = own_keys[previous].time;
            }
            if prior_time > next_time {
                next_time += duration;
            }
        }
        let mut time = prior_time + (next_time - prior_time) * ratio;
        if time < self.first_key_time {
            time += duration;
        } else if time > self.last_key_time {
            time -= duration;
        }
        time
    }

    /// シーケンス同士の等価判定。名前、配列、項目、ID タグ、ウェイト、
    /// テキストキー、サイクル、周波数、範囲、オーナー、蓄積ルートを順に比べる。
    pub fn sequence_equals(&self, other: &ControllerSequence) -> bool {
        if self.name != other.name {
            return false;
        }
        if self.interp_items.len() != other.interp_items.len()
            || self.array_grow_by != other.array_grow_by
        {
            return false;
        }
        for index in 0..self.interp_items.len() {
            if !self.interp_items[index].equals(&other.interp_items[index]) {
                return false;
            }
            if self.id_tags[index] != other.id_tags[index] {
                return false;
            }
        }
        if self.weight != other.weight {
            return false;
        }
        match (&self.text_keys, &other.text_keys) {
            (None, None) => {}
            (Some(a), Some(b)) => {
                if !a.content_equals(b) {
                    return false;
                }
            }
            _ => return false,
        }
        if self.cycle_type != other.cycle_type {
            return false;
        }
        if self.frequency != other.frequency
            || self.first_key_time != other.first_key_time
            || self.last_key_time != other.last_key_time
        {
            return false;
        }
        match (&self.owner, &other.owner) {
            (None, None) => {}
            (Some(a), Some(b)) => {
                if !a.owner_equals(b.as_ref()) {
                    return false;
                }
            }
            _ => return false,
        }
        match (&self.accumulation_root, &other.accumulation_root) {
            (None, None) => true,
            (Some(a), Some(b)) => a.object_id() == b.object_id(),
            _ => false,
        }
    }

    /// 指定インデックスのエントリ表示文字列を得る。補間器が無い項目は空文字列。
    /// プロパティ種別がある場合は "名前\nPROP\nプロパティ種別" 形式になる。
    pub fn get_entry_text(&self, index: usize) -> String {
        let item = &self.interp_items[index];
        if item.controller_interpolator.is_none() {
            return String::new();
        }
        let tag = &self.id_tags[index];
        let name = &tag.av_object_name;
        if !tag.property_type.is_empty() {
            format!("{}\nPROP\n{}", name, tag.property_type)
        } else {
            name.clone()
        }
    }

    /// ストリームへ保存する。リンク処理の後、名前、項目と ID タグ、スカラ、
    /// オーナー、蓄積ルート名、ノートの順に書き出す。
    pub fn save_to_stream(&self, stream: &mut dyn SequenceStreamWriter) {
        stream.link_object();
        stream.serialize_string(&self.name);
        stream.write_value(&(self.interp_items.len() as u32).to_le_bytes());
        stream.write_value(&(self.id_tags.len() as u32).to_le_bytes());
        for (index, item) in self.interp_items.iter().enumerate() {
            stream.save_link_id(item.controller_interpolator.as_ref().map(|o| o.object_id()));
            stream.save_link_id(item.controller.as_ref().map(|o| o.object_id()));
            stream.write_value(&[item.priority]);
            let tag = &self.id_tags[index];
            stream.serialize_string(&tag.av_object_name);
            stream.serialize_string(&tag.property_type);
            stream.serialize_string(&tag.controller_type);
            stream.serialize_string(&tag.controller_id);
            stream.serialize_string(&tag.interpolator_id);
        }
        stream.write_value(&self.weight.to_le_bytes());
        stream.save_link_id(self.text_keys.as_ref().map(|o| o.object_id()));
        stream.write_value(&self.cycle_type.to_le_bytes());
        stream.write_value(&self.frequency.to_le_bytes());
        stream.write_value(&self.first_key_time.to_le_bytes());
        stream.write_value(&self.last_key_time.to_le_bytes());
        stream.save_link_id(self.owner.as_ref().map(|o| o.owner_object_id()));
        stream.serialize_string(&self.accumulation_root_name);
        stream.write_value(&(self.anim_notes.len() as u16).to_le_bytes());
        for note in &self.anim_notes {
            stream.save_link_id(Some(note.object_id()));
        }
    }

    /// ストリーム登録を行う。基底登録が失敗したら false。各項目の補間器と
    /// コントローラ、ID タグ文字列、テキストキー、名前、蓄積ルート名、
    /// ノートの順に登録する。
    pub fn register_streamables(&self, registrar: &mut dyn StreamableRegistrar) -> bool {
        if !registrar.register_object(self.object_id) {
            return false;
        }
        for (index, item) in self.interp_items.iter().enumerate() {
            if let Some(interpolator) = &item.controller_interpolator {
                registrar.register_object(interpolator.object_id());
            }
            if let Some(controller) = &item.controller {
                registrar.register_object(controller.object_id());
            }
            let tag = &self.id_tags[index];
            registrar.register_string(&tag.av_object_name);
            registrar.register_string(&tag.property_type);
            registrar.register_string(&tag.controller_type);
            registrar.register_string(&tag.controller_id);
            registrar.register_string(&tag.interpolator_id);
        }
        if let Some(text_keys) = &self.text_keys {
            registrar.register_object(text_keys.object_id());
        }
        registrar.register_string(&self.name);
        registrar.register_string(&self.accumulation_root_name);
        for note in &self.anim_notes {
            registrar.register_object(note.object_id());
        }
        true
    }

    /// ストリームからリンクを解決する。旧バージョンではテキストキーと各項目の
    /// コントローラだけを読む。新バージョンでは蓄積ルートも読み、種別範囲に
    /// よってノート一覧を消去／解決する。
    pub fn link_objects(&mut self, source: &mut dyn StreamLinkSource) {
        if source.version() < 0x0A01_0068 {
            let text_keys = source.read_text_keys();
            assign_ref(&mut self.text_keys, text_keys);
            for item in self.interp_items.iter_mut() {
                let controller = source.read_controller();
                assign_ref(&mut item.controller, controller);
            }
        } else {
            let text_keys = source.read_text_keys();
            assign_ref(&mut self.text_keys, text_keys);
            let accum = source.read_generic();
            assign_ref(&mut self.accumulation_root, accum);
            let stream_type = source.stream_type();
            if stream_type > 0x15 && stream_type < 0x1D {
                let _discarded = source.read_generic();
                self.anim_notes.clear();
            }
            if stream_type > 0x1C {
                for index in 0..self.anim_notes.len() {
                    if let Some(note) = source.read_note() {
                        self.anim_notes[index] = note;
                    }
                }
            }
        }
    }

    /// 補間器参照を取り出して項目を空にする（原典の AssignInterpolatorRef）。
    ///
    /// 新しい参照を保持し、項目の補間器を取り外し、ID タグ文字列を解放し、
    /// 旧参照を解放して出力へ新しい参照を入れ、最後に新しい参照を解放する
    /// （呼び出し側が保持した分だけが残る）。
    pub fn assign_interpolator_ref(
        &mut self,
        index: usize,
        output: &mut Option<Rc<InterpolatorObject>>,
    ) {
        let new_ref = self.interp_items[index].controller_interpolator.clone();
        if let Some(new_obj) = &new_ref {
            new_obj.add_ref();
        }
        self.interp_items[index].controller_interpolator = None;
        self.id_tags[index].release_strings();
        let old = output.take();
        if old.as_ref().map(|o| o.object_id()) != new_ref.as_ref().map(|n| n.object_id()) {
            if let Some(old_obj) = &old {
                old_obj.release_ref();
            }
            *output = new_ref.clone();
            if let Some(new_obj) = &*output {
                new_obj.add_ref();
            }
        } else {
            *output = old;
        }
        if let Some(new_obj) = &new_ref {
            new_obj.release_ref();
        }
    }

    /// 補間器参照をすべて取り出して解放し、項目配列と ID タグ配列を解放して
    /// から、引き継ぎ処理（本ファイル外の後段処理）へ渡す。
    pub fn clear_interpolator_refs(&mut self, source: &mut ControllerSequence, arg: i32) {
        let _ = arg;
        for index in 0..source.interp_items.len() {
            let mut extracted: Option<Rc<InterpolatorObject>> = None;
            source.assign_interpolator_ref(index, &mut extracted);
            if let Some(object) = extracted {
                object.release_ref();
            }
        }
        source.release_interp_array();
        source.release_id_tag_array();
    }

    /// 補間器配列を解放する（末尾から先頭へ、コントローラ→補間器の順）。
    pub fn release_interp_array(&mut self) {
        for index in (0..self.interp_items.len()).rev() {
            let item = &mut self.interp_items[index];
            if let Some(controller) = item.controller.take() {
                controller.release_ref();
            }
            if let Some(interpolator) = item.controller_interpolator.take() {
                interpolator.release_ref();
            }
        }
        self.interp_items.clear();
    }

    /// ID タグ配列を解放する（末尾から先頭へ、各タグは末尾の文字列から）。
    pub fn release_id_tag_array(&mut self) {
        for index in (0..self.id_tags.len()).rev() {
            self.id_tags[index].release_strings();
        }
        self.id_tags.clear();
    }

    /// ノート配列を解放する（末尾から先頭へ）。
    pub fn release_anim_note_array(&mut self) {
        for index in (0..self.anim_notes.len()).rev() {
            let note = self.anim_notes[index].clone();
            note.release_ref();
        }
        self.anim_notes.clear();
    }

    /// 内容を破棄する（原典のデストラクタ本体）。アクティブならイーズアウトを
    /// 完了させ、項目配列、ID タグ配列、ノート配列、蓄積ルート、テキストキー、
    /// 名前の順に解放する。
    pub fn destroy_contents(&mut self) {
        if self.state.get() != animation_state::INACTIVE {
            self.deactivate(0.0, false);
        }
        if !self.interp_items.is_empty() {
            self.release_interp_array();
        }
        if !self.id_tags.is_empty() {
            self.release_id_tag_array();
        }
        if !self.anim_notes.is_empty() {
            self.release_anim_note_array();
        }
        if let Some(root) = self.accumulation_root.take() {
            root.release_ref();
        }
        self.accumulation_root_name = String::new();
        if let Some(text_keys) = self.text_keys.take() {
            text_keys.release_ref();
        }
        self.name = String::new();
    }

    /// 空きスロットへ補間器を割り当て、インデックスを返す。空きが無ければ
    /// 配列を拡張する（拡張に失敗したら -1）。タグはグループ代入でコピーされ、
    /// 優先度バイトが設定される。
    pub fn assign_slot(
        &mut self,
        interpolator: Option<Rc<InterpolatorObject>>,
        tag: &SequenceIdTag,
        flag: u8,
    ) -> i32 {
        let count = self.interp_items.len();
        let mut index = 0;
        while index < count {
            if self.interp_items[index].controller_interpolator.is_none() {
                break;
            }
            index += 1;
        }
        if index == count {
            self.interp_items.push(InterpArrayItem::default());
            self.id_tags.push(SequenceIdTag::default());
        }
        assign_ref(
            &mut self.interp_items[index].controller_interpolator,
            interpolator,
        );
        self.id_tags[index].assign_group(tag);
        self.interp_items[index].priority = flag;
        index as i32
    }

    /// オブジェクト名（"対象名\nPROP\nプロパティ" 形式も可）を分解し、
    /// コントローラの全ターゲットについて ID タグを組み立ててスロットへ
    /// 割り当てる。割り当てに失敗したら false。
    pub fn assign_controllers(
        &mut self,
        object_name: &str,
        controller: &Rc<ControllerObject>,
    ) -> bool {
        let mut object_part = object_name.to_string();
        let mut property_part = String::new();
        let mut controller_id_part = String::new();
        if let Some(split) = object_part.find('\n') {
            let rest = object_part[split + 1..].to_string();
            object_part.truncate(split);
            property_part = rest;
            if let Some(split2) = property_part.find('\n') {
                controller_id_part = property_part[split2 + 1..].to_string();
                property_part.truncate(split2);
            }
        }
        for index in 0..controller.targets.len() {
            let mut tag = SequenceIdTag::default();
            tag.av_object_name = object_part.clone();
            if property_part == "PROP" {
                tag.property_type = controller_id_part.clone();
            }
            tag.controller_type = controller.type_name.clone();
            tag.controller_id = controller.controller_id.clone().unwrap_or_default();
            tag.interpolator_id = controller.targets[index].0.clone();
            let interpolator = controller.targets[index].1.clone();
            let slot = self.assign_slot(Some(interpolator), &tag, 255);
            if slot == -1 {
                tag.release_strings();
                return false;
            }
            let slot = slot as usize;
            assign_ref(
                &mut self.interp_items[slot].controller,
                Some(controller.clone()),
            );
            tag.release_strings();
        }
        true
    }

    /// クローン処理を行う。基底処理の後、複製シーケンスを探し、項目ごとに
    /// 複製側の補間器／コントローラ／ブレンドと、オーナー、相手、蓄積ルートを
    /// 複製で置き換える（複製が無ければ元のまま）。
    pub fn process_clone(&self, context: &dyn CloneContext) {
        context.process_sequence_base(self);
        let Some(clone) = context.find_clone_sequence(self.object_id) else {
            return;
        };
        for index in 0..self.interp_items.len() {
            if self.interp_items[index].controller_interpolator.is_none() {
                continue;
            }
            if self.owner.is_none() {
                if let Some(interpolator) = &self.interp_items[index].controller_interpolator {
                    interpolator.process_clone(context);
                }
                if let Some(controller) = &self.interp_items[index].controller {
                    controller.process_clone(context);
                }
            } else {
                let mut clone_item = clone.borrow().interp_items[index].clone();
                if self.state.get() != animation_state::INACTIVE {
                    if let Some(interpolator) = &self.interp_items[index].controller_interpolator {
                        if let Some(found) = context.find_clone_object(interpolator.object_id()) {
                            if let Ok(found) = found.downcast::<InterpolatorObject>() {
                                clone_item.controller_interpolator = Some(found);
                            }
                        } else {
                            clone_item = self.interp_items[index].clone();
                        }
                    }
                } else if let Some(interpolator) =
                    &self.interp_items[index].controller_interpolator
                {
                    interpolator.process_clone(context);
                }
                if let Some(controller) = &self.interp_items[index].controller {
                    if let Some(found) = context.find_clone_object(controller.object_id()) {
                        if let Ok(found) = found.downcast::<ControllerObject>() {
                            clone_item.controller = Some(found);
                        }
                    } else {
                        clone_item.controller = self.interp_items[index].controller.clone();
                    }
                }
                if let Some(blend) = &self.interp_items[index].blend_interpolator {
                    if let Some(found) = context.find_clone_object(blend.object_id()) {
                        if let Ok(found) = found.downcast::<BlendInterpolatorObject>() {
                            clone_item.blend_interpolator = Some(found);
                        }
                    }
                }
                clone.borrow_mut().interp_items[index] = clone_item;
            }
        }
        let mut clone_mut = clone.borrow_mut();
        // オーナーは複製があればそれへ、無ければ元のオーナーを引き継ぐ
        // （モデルではオーナー参照をそのまま引き継ぐ）。
        if self.owner.is_some() {
            clone_mut.owner = self.owner.clone();
        }
        if let Some(partner) = &self.time_sync_partner {
            if let Some(found) = context.find_clone_sequence(partner.borrow().object_id) {
                clone_mut.time_sync_partner = Some(found);
            } else {
                clone_mut.time_sync_partner = self.time_sync_partner.clone();
            }
        }
        if let Some(root) = &self.accumulation_root {
            if let Some(found) = context.find_clone_object(root.object_id()) {
                if let Ok(found) = found.downcast::<GenericObject>() {
                    clone_mut.accumulation_root = Some(found);
                }
            } else {
                clone_mut.accumulation_root = self.accumulation_root.clone();
            }
        }
    }

    /// このシーケンスの内容を指定先へコピーする（原典のシーケンス間コピー）。
    ///
    /// `remove` が真なら先に指定先の補間器参照をすべて取り出して解放する。
    /// サイクル種別はループ／クランプの場合だけコピーされ、周波数と範囲は
    /// 常にコピーされる。各項目はコントローラ側の対象検索で対応付けられ、
    /// 空タグでスロットを確保してからブレンド、コントローラ、優先度を移す。
    pub fn copy_to_sequence(&self, destination: &mut ControllerSequence, remove: bool) {
        if remove {
            for index in 0..destination.interp_items.len() {
                let mut extracted: Option<Rc<InterpolatorObject>> = None;
                destination.assign_interpolator_ref(index, &mut extracted);
                if let Some(object) = extracted {
                    object.release_ref();
                }
            }
        }
        if self.cycle_type == 2 || self.cycle_type == 0 {
            destination.cycle_type = self.cycle_type;
        }
        destination.frequency = self.frequency;
        destination.first_key_time = self.first_key_time;
        destination.last_key_time = self.last_key_time;
        for index in 0..self.interp_items.len() {
            let item = &self.interp_items[index];
            if let (Some(_interpolator), Some(controller)) =
                (&item.controller_interpolator, &item.controller)
            {
                let info = &self.id_tags[index];
                let target_index = controller.target_index_for_tag(info);
                if target_index != INVALID_TARGET_INDEX {
                    let interpolator = controller.interpolator_at(target_index);
                    let empty_tag = SequenceIdTag::default();
                    let new_index = destination.assign_slot(interpolator, &empty_tag, 0xFF);
                    if new_index >= 0 {
                        let new_index = new_index as usize;
                        destination.interp_items[new_index].blend_interpolator =
                            item.blend_interpolator.clone();
                        assign_ref(
                            &mut destination.interp_items[new_index].controller,
                            item.controller.clone(),
                        );
                        destination.interp_items[new_index].priority = item.priority;
                    }
                }
            }
        }
    }

}

impl RefCounted for ControllerSequence {
    fn ref_count_cell(&self) -> &Cell<i32> {
        &self.ref_count
    }
    fn object_id(&self) -> u64 {
        self.object_id
    }
    fn destroy(&self) {
        self.destroyed.set(true);
    }
}

/// 動作中シーケンスの配列（原典のアクティブ配列）。重複なく追加し、満杯なら
/// 容量を 2 倍（0 なら 1）に拡張する。
#[derive(Default)]
pub struct ActiveSequenceArray {
    /// 登録済みシーケンス ID。
    pub items: Vec<u64>,
    /// 容量。
    pub capacity: usize,
}

impl ActiveSequenceArray {
    /// ID を探す。無ければ usize::MAX。
    pub fn find(&self, key: u64) -> usize {
        for (index, item) in self.items.iter().enumerate() {
            if *item == key {
                return index;
            }
        }
        usize::MAX
    }
    /// ID を探し、無ければ末尾へ追加してそのインデックスを返す。
    pub fn find_or_add(&mut self, key: u64) -> usize {
        let index = self.find(key);
        if index != usize::MAX {
            return index;
        }
        if self.items.len() == self.capacity {
            self.capacity = if self.capacity > 0 {
                self.capacity * 2
            } else {
                1
            };
        }
        let index = self.items.len();
        self.items.push(key);
        index
    }
}

/// 外部アロケータへの解放通知（原典のメモリマネージャ解放コールバック）。
///
/// アロケータ内部は現代化層のため、実際の解放はランタイム側に委ね、ここでは
/// 呼び出し形 (対象, 9, -1) だけを再現する。
pub fn deallocate_tracked_allocation(object_id: u64, handler: &dyn Fn(u64, u32, i32)) {
    if object_id != 0 {
        handler(object_id, 9, -1);
    }
}

/// コントローラ連鎖のノード（原典のプロパティ連鎖ノード）。
pub trait ControllerChainNode: RefCounted {
    /// 連鎖の先頭リンク（原典の V02）。
    fn first_link(&self) -> Option<Rc<dyn ControllerChainNode>>;
    /// 次のリンク。
    fn next_link(&self) -> Option<Rc<dyn ControllerChainNode>>;
    /// フラグワード。
    fn flags_word(&self) -> u16;
    /// フラグワードを設定する。
    fn set_flags_word(&self, value: u16);
    /// 浮動小数フィールドを設定する。
    fn set_value(&self, value: f32);
}

impl ControllerSequence {
    /// スカラ削除デストラクタ: 内容を破棄する。フラグの bit0 は確保領域の
    /// 解放を指示する（Rust では所有権のドロップが相当する）。
    pub fn delete_with_flags(&mut self, _flags: u32) {
        self.destroy_contents();
    }

    /// 連鎖をたどって目印オブジェクトを探し、見つかればノードのフラグと値を
    /// 書き換えてからコントローラ割り当てを行う（原典の割り当てラッパ）。
    ///
    /// フラグ計算: (自身のワード × 2) | (ノードのフラグ & 0xFFF9) を設定し、
    /// 値をコピーした後で 0xFFEF でマスクする。
    pub fn assign_controllers_via_chain(
        &mut self,
        object_name: &str,
        node: &Rc<dyn ControllerChainNode>,
        marker_object_id: u64,
        source_word: u16,
        source_value: f32,
        controller: &Rc<ControllerObject>,
    ) -> bool {
        let mut found = false;
        if let Some(first) = node.first_link() {
            let mut current = Some(first);
            while let Some(link) = current {
                if link.object_id() == marker_object_id {
                    found = true;
                    break;
                }
                current = link.next_link();
            }
        }
        if !found {
            return false;
        }
        let mut flags = (source_word.wrapping_add(source_word)) | (node.flags_word() & 0xFFF9);
        node.set_flags_word(flags);
        node.set_value(source_value);
        flags = node.flags_word() & 0xFFEF;
        node.set_flags_word(flags);
        self.assign_controllers(object_name, controller)
    }

    /// シーケンスを生成し、登録フックへ渡す（原典の生成＋初期化）。
    pub fn create_and_register(param: u32, register: &mut dyn FnMut(&SequenceRef, u32)) -> SequenceRef {
        let sequence = Self::create_sequence();
        register(&sequence, param);
        sequence
    }

    /// デバッグ表示用の文字列群を出力配列へ追加する。基本情報（名前、項目数、
    /// ウェイト、補間器の有無、イーズイン／アウト、持続時間、オフセット、
    /// 開始、終了、合計、周波数、その他）と、項目ごとのキー／値ペアを
    /// 原典の順序で追加する。
    ///
    /// 注: 各エントリの書式文字列そのものはランタイム初期化されるグローバル
    /// で、静的バイナリからは復元できない（未証明）。ここではフィールド順と
    /// 値の対応だけを再現する。
    pub fn append_viewer_strings(&self, output: &mut Vec<String>) {
        output.push("NiControllerSequence".to_string());
        output.push(format!("m_kName = {}", self.name));
        output.push(format!("m_uiNumControlledBlocks = {}", self.interp_items.len()));
        output.push(format!("m_fWeight = {}", self.weight));
        output.push(format!(
            "m_spTextKeyData = {}",
            if self.text_keys.is_some() { "set" } else { "null" }
        ));
        output.push(format!("m_fEaseInTime = {}", self.start_time));
        output.push(format!("m_fEaseOutTime = {}", self.end_time));
        output.push(format!(
            "m_fDuration = {}",
            self.last_key_time - self.first_key_time
        ));
        output.push(format!("m_fSequenceOffset = {}", self.sequence_offset));
        output.push(format!("m_fStartTime = {}", self.first_key_time));
        output.push(format!("m_fEndTime = {}", self.last_key_time));
        output.push(format!(
            "m_fTotalDuration = {}",
            self.last_key_time - self.first_key_time
        ));
        output.push(format!("m_fFrequency = {}", self.frequency));
        output.push(format!("m_fDestFrame = {}", self.destination_frame));
        for (index, item) in self.interp_items.iter().enumerate() {
            let tag = &self.id_tags[index];
            output.push(format!("IDTag[{}]", index));
            output.push(format!(
                "{} {} {}",
                tag.av_object_name, tag.controller_type, item.priority
            ));
        }
    }
}

/// ストリームのオブジェクト表（インデックス引き用）。
pub trait StreamObjectTable {
    /// ストリームのバージョン。
    fn version(&self) -> u32;
    /// オブジェクト総数。
    fn object_count(&self) -> usize;
    /// インデックス位置のオブジェクト（新形式）。
    fn object_at(&self, index: usize) -> Option<Rc<GenericObject>>;
    /// インデックス位置のオブジェクト（旧形式の取得経路）。
    fn legacy_object_at(&self, index: usize) -> Option<Rc<GenericObject>>;
}

/// ストリームからインデックスでオブジェクトを得る。範囲外なら None。
/// バージョン 0x05000000 未満では旧形式の取得経路を使う。
pub fn stream_get_object(table: &dyn StreamObjectTable, index: usize) -> Option<Rc<GenericObject>> {
    if index >= table.object_count() {
        return None;
    }
    if table.version() < 0x0500_0000 {
        table.legacy_object_at(index)
    } else {
        table.object_at(index)
    }
}

/// 旧形式シーケンスのコントローラ情報。
#[derive(Clone, Debug)]
pub struct OldControllerInfo {
    /// オブジェクトフラグ。
    pub flags: u16,
    /// 周波数。
    pub frequency: f32,
    /// 最初のキー時刻。
    pub lo_key_time: f32,
    /// 最後のキー時刻。
    pub hi_key_time: f32,
}

/// 旧形式シーケンス（変換元）。
#[derive(Clone, Debug)]
pub struct OldSequenceData {
    /// シーケンス名。
    pub name: String,
    /// 対象オブジェクト名の一覧（コントローラと対応）。
    pub object_names: Vec<Option<String>>,
    /// コントローラ情報の一覧（オブジェクトと対応）。
    pub controllers: Vec<Option<OldControllerInfo>>,
    /// テキストキーデータ。
    pub text_keys: Option<Rc<TextKeyData>>,
}

impl ControllerSequence {
    /// 旧形式の要素を 1 件取り込む。対象オブジェクト名を ID タグにし、
    /// コントローラ情報を保持する項目を追加する。
    pub fn add_from_old(&mut self, object_name: &str, controller: &OldControllerInfo) {
        let _ = controller;
        let mut tag = SequenceIdTag::default();
        tag.av_object_name = object_name.to_string();
        self.id_tags.push(tag);
        self.interp_items.push(InterpArrayItem::default());
    }

    /// 旧形式シーケンスを新形式へ変換する。最初の有効なペアからサイクル種別
    /// （フラグの bit1-2 を取り、2 と 0 以外は 0 に丸める）、周波数、最初と
    /// 最後のキー時刻を取り、残りを順に取り込む。テキストキーと蓄積ルート名
    /// （空文字列）を引き継ぐ。
    pub fn convert_old_sequence(old: &OldSequenceData) -> SequenceRef {
        let sequence = Self::new(old.name.clone());
        {
            let mut seq = sequence.borrow_mut();
            let count = old.controllers.len();
            seq.interp_items.reserve(count);
            let mut first = true;
            for index in 0..count {
                let object_name = old.object_names.get(index).cloned().flatten();
                let controller = old.controllers.get(index).cloned().flatten();
                if let (Some(object_name), Some(controller)) = (object_name, controller) {
                    if first {
                        let mut cycle = ((controller.flags >> 1) & 3) as i32;
                        if cycle != 2 && cycle != 0 {
                            cycle = 0;
                        }
                        seq.cycle_type = cycle;
                        seq.frequency = controller.frequency;
                        first = false;
                        seq.first_key_time = controller.lo_key_time;
                        seq.last_key_time = controller.hi_key_time;
                    }
                    seq.add_from_old(&object_name, &controller);
                }
            }
            seq.text_keys = old.text_keys.clone();
            seq.accumulation_root_name = String::new();
        }
        sequence
    }
}

/// 接続対象ノード（原典の NiAVObject 相当）の抽象。コントローラとしての
/// 操作（ターゲット表、トレッドスロット等）は既定実装で無効にし、該当する
/// 型だけが上書きする。
pub trait AttachNode: RefCounted {
    /// ノード名。
    fn node_name(&self) -> &str;
    /// 指定 RTTI 型かどうか（継承連鎖をたどる）。
    fn is_kind_of(&self, rtti_name: &str) -> bool;
    /// 名前で子孫オブジェクトを探す。
    fn find_named_object(&self, name: &str) -> Option<Rc<dyn AttachNode>>;
    /// 指定型のコントローラを得る。
    fn get_controller(&self, rtti_name: &str) -> Option<Rc<dyn AttachNode>>;
    /// コントローラを接続する。
    fn attach_controller(&self, controller: &Rc<dyn AttachNode>);
    /// ターゲットノードを設定する（コントローラ用）。
    fn set_target_node(&self, target: &Rc<dyn AttachNode>);
    /// フラグへビットを立てる（原典の flags08 |= 0x20）。
    fn add_flags(&self, mask: u16);
    /// 対象フラグへビットを立てる（原典の flags30 |= 0x80）。
    fn add_target_flags(&self, mask: u32) {
        let _ = mask;
    }
    /// コントローラ連鎖の次リンクを設定する。
    fn set_chain_next(&self, next: Option<Rc<dyn AttachNode>>);
    /// モーフインデックス数（原典の対象数取得）。
    fn morph_index_count(&self) -> usize {
        0
    }
    /// ターゲット総数（マルチターゲット変換コントローラ用）。
    fn target_count(&self) -> u16 {
        0
    }
    /// インデックス位置のターゲット。
    fn target_at(&self, index: u16) -> Option<Rc<dyn AttachNode>> {
        let _ = index;
        None
    }
    /// ターゲットを設定する。
    fn set_target_at(&self, index: u16, node: &Rc<dyn AttachNode>) {
        let _ = (index, node);
    }
    /// ブレンドスロットのフラグへビットを立てる（変換コントローラ用）。
    fn add_blend_flags(&self, index: u16, mask: u8) {
        let _ = (index, mask);
    }
    /// ノード値からスロットインデックスを探す（トレッド用）。
    fn find_index_by_value(&self, node: &Rc<dyn AttachNode>) -> u16 {
        let _ = node;
        INVALID_TARGET_INDEX
    }
    /// 新規エントリを追加する（トレッド用）。
    fn add_entry(&self, node: &Rc<dyn AttachNode>, sequence_index: i32, morph_target_name: &str) {
        let _ = (node, sequence_index, morph_target_name);
    }
    /// 既存スロットへエントリを設定する（トレッド用）。
    fn set_slot_entry(
        &self,
        slot: u16,
        node: &Rc<dyn AttachNode>,
        sequence_index: i32,
        morph_target_name: &str,
    ) {
        let _ = (slot, node, sequence_index, morph_target_name);
    }
    /// ブレンドスロットのフラグへビットを立てる（トレッド用、通し番号）。
    fn add_tread_blend_flags(&self, index: i32, mask: u8) {
        let _ = (index, mask);
    }
}

/// 接続処理のオーナー情報。
pub struct AttachOwner {
    /// ルートノード。
    pub root: Rc<dyn AttachNode>,
    /// オーナーのコントローラ連鎖先頭。
    pub controller_chain: Option<Rc<dyn AttachNode>>,
    /// 蓄積ルートをスキップするかどうか。
    pub skip_accumulation: bool,
    /// 蓄積ルートノード。
    pub accumulation_root: Option<Rc<dyn AttachNode>>,
}

/// ターゲットへ変換コントローラとトレッドコントローラを接続する
/// （原典の接続処理本体）。
///
/// 対象の既存コントローラを探し、無ければ必要な数だけ生成する。変換系の
/// タグでは対象ノードをコントローラのターゲット表へ登録し、トレッド系の
/// タグではモーフターゲットごとにスロットを割り当てる。生成したら true。
pub fn attach_sequence_controllers(
    sequence: &mut ControllerSequence,
    target: &Rc<dyn AttachNode>,
    root: &Rc<dyn AttachNode>,
    owner: &mut AttachOwner,
    accumulation_node: Option<&Rc<dyn AttachNode>>,
    transform_controller: Option<Rc<dyn AttachNode>>,
    tread_controller: Option<Rc<dyn AttachNode>>,
    create_transform: &dyn Fn(u16) -> Rc<dyn AttachNode>,
    create_tread: &dyn Fn(u16, u16) -> Rc<dyn AttachNode>,
) -> bool {
    let mut created = false;
    let mut transform = transform_controller;
    let mut tread = tread_controller;
    let mut morph_entries: u16 = 0;
    let mut morph_target_count: u16 = 0;
    for index in 0..sequence.interp_items.len() {
        let tag = &sequence.id_tags[index];
        if !tag.controller_type.is_empty() && tag.controller_type == TREAD_CONTROLLER_TYPE {
            morph_target_count += sequence.interp_items[index].morph_target_names.len() as u16;
            morph_entries += 1;
        }
    }
    if transform.is_none() || (tread.is_none() && morph_entries > 0) {
        let mut existing_targets: u16 = 0;
        let morph_index_node = if owner.root.is_kind_of("NiNode") {
            Some(owner.root.clone())
        } else {
            None
        };
        if let Some(node) = &morph_index_node {
            existing_targets = (node.morph_index_count() as i32 - morph_target_count as i32) as u16;
        } else {
            for index in 0..sequence.interp_items.len() {
                let controller_type = &sequence.id_tags[index].controller_type;
                if !controller_type.is_empty() {
                    let bytes = controller_type.as_bytes();
                    if bytes.len() > 7 && bytes[2] == b'T' && bytes[7] == b'f' {
                        existing_targets += 1;
                    }
                }
            }
        }
        if existing_targets == 0 && morph_entries == 0 {
            return false;
        }
        if existing_targets > 0 && transform.is_none() {
            let controller = create_transform(existing_targets);
            controller.set_target_node(target);
            controller.add_flags(0x20);
            created = true;
            if target.object_id() == owner.root.object_id() {
                target.attach_controller(&controller);
                controller.set_chain_next(owner.controller_chain.clone());
                owner.controller_chain = Some(controller.clone());
            }
            transform = Some(controller);
        }
        if morph_entries > 0 && tread.is_none() {
            let controller = create_tread(morph_entries, morph_target_count);
            controller.set_target_node(target);
            controller.add_flags(0x20);
            created = true;
            if target.object_id() == owner.root.object_id() {
                target.attach_controller(&controller);
                controller.set_chain_next(owner.controller_chain.clone());
                owner.controller_chain = Some(controller.clone());
            }
            tread = Some(controller);
        }
    }
    let mut tread_index: i32 = 0;
    for index in 0..sequence.interp_items.len() {
        let tag = sequence.id_tags[index].clone();
        let bytes = tag.controller_type.as_bytes();
        let is_transform_type =
            !tag.controller_type.is_empty() && bytes.len() > 7 && bytes[2] == b'T' && bytes[7] == b'f';
        if is_transform_type {
            let Some(found) = root.find_named_object(&tag.av_object_name) else {
                continue;
            };
            if owner.skip_accumulation {
                if let Some(accum) = accumulation_node {
                    if found.object_id() == accum.object_id() {
                        continue;
                    }
                }
            }
            let blend_controller = found.get_controller("NiBlendTransformInterpolator");
            let Some(transform) = &transform else { continue };
            let mut slot = INVALID_TARGET_INDEX;
            for i in 0..transform.target_count() {
                if transform
                    .target_at(i)
                    .map(|t| t.object_id())
                    == Some(found.object_id())
                {
                    slot = i;
                    break;
                }
            }
            if slot == INVALID_TARGET_INDEX {
                for i in 0..transform.target_count() {
                    if transform.target_at(i).is_none() {
                        transform.set_target_at(i, &found);
                        found.add_target_flags(0x80);
                        slot = i;
                        break;
                    }
                }
                if slot == INVALID_TARGET_INDEX {
                    continue;
                }
            } else {
                transform.set_target_at(slot, &found);
                found.add_target_flags(0x80);
            }
            if found.node_name() != "Bip01" {
                if let Some(blend) = &blend_controller {
                    found.attach_controller(blend);
                }
            }
            sequence.interp_items[index].attached_controller = Some(transform.clone());
            transform.add_blend_flags(slot, 1);
        } else if !tag.controller_type.is_empty() && tag.controller_type == TREAD_CONTROLLER_TYPE {
            let Some(tread) = &tread else { continue };
            let target_names = sequence.interp_items[index].morph_target_names.clone();
            for name in &target_names {
                let found = root.find_named_object(name);
                let Some(found) = found else { continue };
                let slot = tread.find_index_by_value(&found);
                if slot == INVALID_TARGET_INDEX {
                    tread.add_entry(&found, tread_index, name);
                } else {
                    tread.set_slot_entry(slot, &found, tread_index, name);
                }
            }
            sequence.interp_items[index].attached_controller = Some(tread.clone());
            tread.add_tread_blend_flags(tread_index, 1);
            tread_index += 1;
        }
    }
    created
}

#[cfg(test)]
mod tests {
    use super::*;

    fn make_sequence() -> SequenceRef {
        let seq = ControllerSequence::new("Test");
        {
            let mut s = seq.borrow_mut();
            s.first_key_time = 0.0;
            s.last_key_time = 2.0;
            s.frequency = 1.0;
            s.cycle_type = 0;
        }
        seq
    }

    #[test]
    fn scaled_time_loops_and_hits_end_exactly() {
        let seq = make_sequence();
        let s = seq.borrow();
        // 初回は累積 0 から開始し、時刻そのものがデルタになる。
        assert_eq!(s.compute_scaled_time(0.5, true), 0.5);
        // ちょうど終端に到達した場合は終端を返す（開始へ巻き戻さない）。
        assert_eq!(s.compute_scaled_time(2.0, true), 2.0);
        // 終端を超えたら折り返す。
        assert_eq!(s.compute_scaled_time(2.5, true), 0.5);
    }

    #[test]
    fn scaled_time_clamps_for_clamp_cycle() {
        let seq = make_sequence();
        seq.borrow_mut().cycle_type = 2;
        let s = seq.borrow();
        assert_eq!(s.compute_scaled_time(1.0, true), 1.0);
        assert_eq!(s.compute_scaled_time(5.0, true), 2.0);
    }

    #[test]
    fn start_and_update_advances_scaled_time() {
        let seq = make_sequence();
        assert!(seq.borrow_mut().start_sequence(0, true, 1.0, 0.0, None, false));
        // 開始直後はオフセットが -時刻 になり、ローカル時刻 0 から累積する。
        seq.borrow_mut().update(0.25, true);
        assert_eq!(seq.borrow().scaled_time.get(), 0.0);
        seq.borrow_mut().update(0.75, true);
        assert_eq!(seq.borrow().scaled_time.get(), 0.5);
    }

    #[test]
    fn matches_text_keys_excludes_morph_keys() {
        let a = ControllerSequence::new("A");
        let b = ControllerSequence::new("B");
        a.borrow_mut().text_keys = Some(TextKeyData::new(vec![
            TextKey { time: 0.0, text: "start".into() },
            TextKey { time: 1.0, text: "m:blink".into() },
        ]));
        b.borrow_mut().text_keys = Some(TextKeyData::new(vec![
            TextKey { time: 0.0, text: "start".into() },
            TextKey { time: 0.5, text: "end".into() },
        ]));
        // "end" が a に無いので不一致。
        assert!(!a.borrow().matches_text_keys(&b.borrow()));
        b.borrow_mut().text_keys = Some(TextKeyData::new(vec![
            TextKey { time: 0.0, text: "start".into() },
            TextKey { time: 1.0, text: "m:other".into() },
        ]));
        // モーフキーは対象外なので "start" のみで一致する。
        assert!(a.borrow().matches_text_keys(&b.borrow()));
    }

    #[test]
    fn morphed_time_maps_between_morph_keys() {
        let partner = ControllerSequence::new("P");
        {
            let mut p = partner.borrow_mut();
            p.first_key_time = 0.0;
            p.last_key_time = 2.0;
            p.text_keys = Some(TextKeyData::new(vec![
                TextKey { time: 0.0, text: "m:a".into() },
                TextKey { time: 2.0, text: "m:b".into() },
            ]));
        }
        let own = ControllerSequence::new("O");
        {
            let mut o = own.borrow_mut();
            o.first_key_time = 0.0;
            o.last_key_time = 4.0;
            o.text_keys = Some(TextKeyData::new(vec![
                TextKey { time: 1.0, text: "m:a".into() },
                TextKey { time: 3.0, text: "m:b".into() },
            ]));
        }
        // 相手の 1.0 は a(0) と b(2) の中点 → 自身では a(1) と b(3) の中点 2.0。
        let t = own.borrow().get_morphed_time(&partner.borrow(), 1.0);
        assert!((t - 2.0).abs() < 1e-6);
    }

    #[test]
    fn id_tag_palette_round_trip() {
        let mut tag = SequenceIdTag::default();
        tag.pending_palette_offsets = Some([0, 4, -1, 8, -1]);
        tag.load_from_palette("abc\0def\0ghij\0");
        assert_eq!(tag.av_object_name, "abc");
        assert_eq!(tag.property_type, "def");
        assert_eq!(tag.controller_type, "");
        assert_eq!(tag.controller_id, "ghij");
    }

    #[test]
    fn ref_pointer_array_counts_nonempty() {
        let mut array = RefPointerArray::default();
        let obj = GenericObject::new();
        array.set_entry(0, &Some(obj.clone()));
        assert_eq!(array.nonempty_count, 1);
        array.set_entry(0, &None);
        assert_eq!(array.nonempty_count, 0);
        array.set_entry(3, &Some(obj));
        assert_eq!(array.capacity, 4);
        assert_eq!(array.nonempty_count, 1);
    }
}
