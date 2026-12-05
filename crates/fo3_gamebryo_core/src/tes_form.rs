//! TESForm 基底部分と MagicItem 系フォームの構築。
//!
//! フォーム基底部分は、種別バイト (+0x04)、フラグ DWORD (+0x08)、
//! フォーム ID (+0x0c)、および 0 初期化される 2 つの DWORD
//! (+0x10 / +0x14) を持つ。構築時、フラグは 8 になり、フォーム ID は
//! まず 0 になる。
//!
//! カレントファイルが設定されていて、そのファイルのコンパイル中
//! フラグが立っていない場合、基底構築は続けて次を行う: ファイルの
//! 次 ID カウンタから未使用のフォーム ID を割り当てて +0x0c に入れ、
//! ファイルが持つフォームリストエントリをフォーム自身のリスト
//! 先頭 (+0x10) に登録し、割り当て ID が 0x7ff 以下の場合は ID を
//! 0x800 に置き換え、最後にフォームをグローバルなフォーム登録簿へ
//! ID をキーとして登録する。カレントファイルが無い場合、または
//! コンパイル中フラグが立っている場合は、ID 0 のまま登録も行わない。
//! `new` はカレントファイル無しの構築、`new_in_current_file` は
//! カレントファイル付きの構築を表す。
//!
//! MagicItem 系フォームは、基底部分の後ろに MagicItem コンポーネント
//! (名前ポインタ + フラグ + 効果リスト) を内包する。コンポーネントの
//! 構築は、名前とフラグを 0 にし、効果リストを空 (全フィールド 0) に
//! する。vtable ポインタは Rust の型で表すため、モデルには保持しない
//! (BsExtraData と同じ規約)。

use std::collections::{BTreeMap, BTreeSet};

/// フォーム基底部分 (レイアウト +0x00 から +0x18 まで)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct TesFormBase {
    /// 種別バイト (レイアウト +0x04)。構築時は 0。
    form_type: u8,
    /// フラグ DWORD (レイアウト +0x08)。構築時は 8。
    flags: u32,
    /// フォーム ID (レイアウト +0x0c)。カレントファイル無しの構築では
    /// 0。カレントファイル付きの構築では割り当てられた ID (0x7ff 以下
    /// の場合は 0x800 に置き換わる)。
    form_id: u32,
    /// フォームリスト先頭の値 (レイアウト +0x10)。構築時は 0。
    /// カレントファイル付きの構築でファイルがエントリを持つ場合は、
    /// そのエントリの解決値が入る。
    field_10: u32,
    /// フォームリストの次ノード (レイアウト +0x14)。構築時は 0
    /// (新規フォームのリストは空で、次ノードは無い)。
    field_14: u32,
}

impl TesFormBase {
    /// 基底部分を構築する (カレントファイル無し): 種別 0、フラグ 8、
    /// フォーム ID 0、+0x10 / +0x14 は 0。登録簿への登録は行わない。
    pub fn new() -> Self {
        Self {
            form_type: 0,
            flags: 8,
            form_id: 0,
            field_10: 0,
            field_14: 0,
        }
    }

    /// 基底部分をカレントファイル付きで構築する。
    ///
    /// ファイルのコンパイル中フラグが立っている場合は `new` と同じ
    /// (ID 0、登録なし、カウンタも不変)。そうでない場合は、ファイルの
    /// 次 ID カウンタから、登録簿で使用中でない最初の ID を割り当て
    /// (カウンタは割り当てた ID の次へ進む)、ファイルのフォームリスト
    /// エントリがあればその解決値を +0x10 に入れ、割り当て ID が
    /// 0x7ff 以下なら ID を 0x800 に置き換え (この範囲では、置き換えに
    /// 先立つ登録簿からの削除は割り当て側の未使用保証により対象が
    /// 無く、ファイルカウンタの巻き戻し条件も成立しない)、最後に
    /// フォームを登録簿へ ID をキーとして登録する。
    pub fn new_in_current_file(file: &mut CurrentFile, registry: &mut FormRegistry) -> Self {
        let mut base = Self::new();
        if file.compiling() {
            return base;
        }
        base.form_id = file.allocate_form_id(registry);
        if file.form_list_entry() != 0 {
            base.field_10 = file.effective_form_list_entry();
        }
        if base.form_id <= 0x7ff {
            // フラグのビット 14 が立っている場合は登録の先行挿入を
            // 行わずに ID の置き換えだけを行う (構築直後のフラグは
            // 8 なので、この経路ではビット 14 は常に立っていない)。
            if base.flags & 0x4000 == 0 {
                registry.register(0x800, base);
            }
            base.form_id = 0x800;
        }
        if base.form_id != 0 {
            registry.register(base.form_id, base);
        }
        base
    }

    /// 種別バイト (レイアウト +0x04)。
    pub fn form_type(&self) -> u8 {
        self.form_type
    }

    /// フラグ DWORD (レイアウト +0x08)。
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// フォーム ID (レイアウト +0x0c)。
    pub fn form_id(&self) -> u32 {
        self.form_id
    }

    /// DWORD フィールド (レイアウト +0x10)。
    pub fn field_10(&self) -> u32 {
        self.field_10
    }

    /// DWORD フィールド (レイアウト +0x14)。
    pub fn field_14(&self) -> u32 {
        self.field_14
    }
}

impl Default for TesFormBase {
    fn default() -> Self {
        Self::new()
    }
}

/// フォーム基底の破棄における外部効果。いずれも、この基底部分の
/// 外側にある対象へ作用するため呼び出し側が供給する。各フックは、
/// 原典の破棄処理が対応する効果を起こす正確な位置で呼ばれる
/// (`TesFormBase::destroy` の手順を参照)。
pub struct TesFormTeardownHooks {
    /// 形式固有の事前破棄処理。リスト先頭の排出より前に呼ばれる。
    pub pre_teardown: fn(*mut TesFormBase),
    /// +0x10 のリスト先頭を排出する。引数は先頭のアドレス
    /// (基底先頭 + 0x10)。破棄の中で 2 回、同じアドレスで呼ばれる。
    pub drain_list_head: fn(*mut u8),
    /// 第 1 のグローバルが存在する場合の、フォームマップからの
    /// 除去。第 2 引数は原典どおり常に 0。
    pub remove_from_form_map: fn(*mut TesFormBase, u32),
    /// フォームマップ除去に続く第 2 の除去呼び出し。
    pub remove_from_form_map_followup: fn(*mut TesFormBase),
    /// 第 2 のグローバルが存在する場合の除去呼び出し。
    pub remove_secondary: fn(*mut TesFormBase),
    /// グローバルカウンタを 1 つ減らす。減らした結果カウンタが
    /// 0 になった場合は true を返す。
    pub decrement_global_counter: fn() -> bool,
    /// グローバルカウンタが 0 になったときに呼ばれる。
    pub counter_reached_zero: fn(),
}

impl TesFormBase {
    /// フォーム基底部分の破棄。原典の手順どおりに次を行う:
    ///
    /// 1. テーブルワード (+0x00) に呼び出し側が渡した値を書き戻す。
    /// 2. 事前破棄フックを呼ぶ。
    /// 3. +0x10 のリスト先頭を排出する (1 回目)。
    /// 4. フラグ (+0x08) のビット 14 が立っていない場合のみ:
    ///    第 1 のグローバルが存在すればフォームマップ除去フック
    ///    (引数 0) とそれに続く除去フックを呼び、第 2 のグローバル
    ///    が存在すれば第 2 の除去フックを呼ぶ。ビット 14 が
    ///    立っている場合はこの 2 群をどちらも行わない。
    /// 5. グローバルカウンタを減らすフックを呼び、それが 0 への
    ///    到達を報告した場合は到達フックを呼ぶ。
    /// 6. +0x10 のリスト先頭を排出する (2 回目、最後)。
    ///
    /// +0x10 / +0x14 の 2 ワードは、構築側では DWORD として保持
    /// されるが、破棄では原典どおり侵入型リストの先頭
    /// {データ @+0x10, 次 @+0x14} として解釈し、生オフセットで
    /// 先頭アドレスを排出フックへ渡す。テーブルワードとフラグも
    /// 原典のレイアウト (+0x00 / +0x08) で生オフセット読み書き
    /// する。呼び出し側は、この基底部分が原典レイアウトの
    /// オブジェクト先頭に置かれていることを保証する。
    pub fn destroy(
        &mut self,
        own_vtable: u32,
        first_global_present: bool,
        second_global_present: bool,
        hooks: &TesFormTeardownHooks,
    ) {
        let state = self as *mut TesFormBase;
        unsafe {
            let base = state as *mut u8;
            (base as *mut u32).write(own_vtable);
            (hooks.pre_teardown)(state);
            (hooks.drain_list_head)(base.add(0x10));
            let flags = (base.add(0x08) as *const u32).read();
            if (flags >> 14) & 1 == 0 {
                if first_global_present {
                    (hooks.remove_from_form_map)(state, 0);
                    (hooks.remove_from_form_map_followup)(state);
                }
                if second_global_present {
                    (hooks.remove_secondary)(state);
                }
            }
            if (hooks.decrement_global_counter)() {
                (hooks.counter_reached_zero)();
            }
            (hooks.drain_list_head)(base.add(0x10));
        }
    }
}

/// カレントファイル (フォーム ID の割り当て元となるファイル) の、
/// 基底構築に関わる部分のモデル。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct CurrentFile {
    /// 次 ID カウンタ (レイアウト +0x194)。割り当てのたびに進む。
    /// 下位 24 ビットが 0x7fffff に達すると、上位バイトを保ったまま
    /// 下位は 0x800 から数え直す。
    next_form_id: u32,
    /// フォームリストエントリの生値 (レイアウト +0x198)。0 は
    /// エントリ無しを表し、その場合はフォームのリストへ何も入れない。
    form_list_entry: u32,
    /// フォームリストエントリをその +0x04 リンク連鎖の末尾まで
    /// たどった解決値。連鎖が無い (エントリの +0x04 が 0) 場合は 0 で、
    /// その場合はエントリの生値自体がフォームのリストに入る。
    form_list_entry_resolved: u32,
    /// コンパイル中フラグ (レイアウト +0x5ac)。ファイルのフォーム
    /// リスト確定処理が走っている間だけ立ち、その間は新規フォームへ
    /// の ID 割り当てと登録が行われない。
    compiling: bool,
}

impl CurrentFile {
    /// カレントファイルの状態を作る。
    pub fn new(
        next_form_id: u32,
        form_list_entry: u32,
        form_list_entry_resolved: u32,
        compiling: bool,
    ) -> Self {
        Self {
            next_form_id,
            form_list_entry,
            form_list_entry_resolved,
            compiling,
        }
    }

    /// 次 ID カウンタ (レイアウト +0x194) の現在値。
    pub fn next_form_id(&self) -> u32 {
        self.next_form_id
    }

    /// フォームリストエントリの生値 (レイアウト +0x198)。
    pub fn form_list_entry(&self) -> u32 {
        self.form_list_entry
    }

    /// コンパイル中フラグ (レイアウト +0x5ac) が立っているか。
    pub fn compiling(&self) -> bool {
        self.compiling
    }

    /// フォームのリストに入るエントリの実効値: 解決値が 0 でなければ
    /// 解決値、0 なら生値自体。
    fn effective_form_list_entry(&self) -> u32 {
        if self.form_list_entry_resolved != 0 {
            self.form_list_entry_resolved
        } else {
            self.form_list_entry
        }
    }

    /// 次 ID カウンタから未使用の ID を 1 つ割り当てる。カウンタの
    /// 値が使用中なら次の値へ進めて再試行し、空きが見つかったら
    /// その ID を返し、カウンタは返した ID の次を指す。
    fn allocate_form_id(&mut self, registry: &FormRegistry) -> u32 {
        loop {
            let candidate = self.next_form_id;
            let next = candidate.wrapping_add(1);
            self.next_form_id = if next & 0x00ff_ffff >= 0x007f_ffff {
                (next & 0xff00_0000) + 0x800
            } else {
                next
            };
            if !registry.is_id_used(candidate) {
                return candidate;
            }
        }
    }
}

/// グローバルなフォーム登録簿: フォーム ID をキーとして構築済み
/// フォームの基底部分を保持する。登録は同じキーへの再登録で値を
/// 上書きする。登録簿とは別に、割り当て時に使用中として扱う ID の
/// 集合 (登録簿以外の経路で使用中の ID) を持つ。
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct FormRegistry {
    /// ID をキーとする登録済みフォーム。
    forms: BTreeMap<u32, TesFormBase>,
    /// 登録簿以外で使用中の ID の集合。
    also_used_ids: BTreeSet<u32>,
}

impl FormRegistry {
    /// 空の登録簿を作る。
    pub fn new() -> Self {
        Self::default()
    }

    /// フォームを ID をキーとして登録する (同じキーは上書き)。
    pub fn register(&mut self, form_id: u32, form: TesFormBase) {
        self.forms.insert(form_id, form);
    }

    /// ID で登録済みフォームを引く。
    pub fn lookup(&self, form_id: u32) -> Option<TesFormBase> {
        self.forms.get(&form_id).copied()
    }

    /// その ID のフォームが登録されているか。
    pub fn is_registered(&self, form_id: u32) -> bool {
        self.forms.contains_key(&form_id)
    }

    /// 登録済みフォームの数。
    pub fn registered_count(&self) -> usize {
        self.forms.len()
    }

    /// ID が使用中か: 登録簿に有るか、登録簿以外の使用中集合に有るか。
    pub fn is_id_used(&self, form_id: u32) -> bool {
        self.forms.contains_key(&form_id) || self.also_used_ids.contains(&form_id)
    }

    /// 登録簿以外の経路で使用中の ID として印を付ける。
    pub fn reserve_id(&mut self, form_id: u32) {
        self.also_used_ids.insert(form_id);
    }
}

/// MagicItem コンポーネントの効果リスト (コンポーネント +0x0c の
/// サブオブジェクト)。構築時は全フィールド 0 (空リスト)。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MagicItemEffectList {
    /// 先頭アイテムへのリンク (レイアウト +0x04)。構築時は 0。
    first_item: u32,
    /// 次ノードへのリンク (レイアウト +0x08)。構築時は 0。
    next: u32,
    /// DWORD フィールド (レイアウト +0x0c)。構築時は 0。
    field_0c: u32,
}

impl MagicItemEffectList {
    /// 空の効果リストを構築する (全フィールド 0)。
    pub fn new() -> Self {
        Self {
            first_item: 0,
            next: 0,
            field_0c: 0,
        }
    }

    /// 先頭アイテムへのリンク (レイアウト +0x04)。
    pub fn first_item(&self) -> u32 {
        self.first_item
    }

    /// 次ノードへのリンク (レイアウト +0x08)。
    pub fn next(&self) -> u32 {
        self.next
    }

    /// DWORD フィールド (レイアウト +0x0c)。
    pub fn field_0c(&self) -> u32 {
        self.field_0c
    }
}

impl Default for MagicItemEffectList {
    fn default() -> Self {
        Self::new()
    }
}

/// MagicItem コンポーネント (名前 + フラグ + 効果リスト)。
/// 構築時は名前とフラグが 0 になり、効果リストは空になる。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MagicItemComponent {
    /// 名前ポインタ値 (レイアウト +0x04)。構築時は 0。
    name: u32,
    /// フラグ DWORD (レイアウト +0x08、2 つのワード)。構築時は 0。
    flags: u32,
    /// 効果リスト (レイアウト +0x0c)。
    effects: MagicItemEffectList,
}

impl MagicItemComponent {
    /// コンポーネントを構築する: 名前 0、フラグ 0、効果リストは空。
    pub fn new() -> Self {
        Self {
            name: 0,
            flags: 0,
            effects: MagicItemEffectList::new(),
        }
    }

    /// 名前ポインタ値 (レイアウト +0x04)。
    pub fn name(&self) -> u32 {
        self.name
    }

    /// フラグ DWORD (レイアウト +0x08)。
    pub fn flags(&self) -> u32 {
        self.flags
    }

    /// 効果リスト (レイアウト +0x0c)。
    pub fn effects(&self) -> &MagicItemEffectList {
        &self.effects
    }
}

impl Default for MagicItemComponent {
    fn default() -> Self {
        Self::new()
    }
}

/// MagicItemForm: フォーム基底部分の直後 (+0x18) に MagicItem
/// コンポーネントを内包するフォーム。構築は基底部分の構築と
/// コンポーネントの構築だけからなる。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MagicItemForm {
    /// フォーム基底部分 (レイアウト +0x00)。
    base: TesFormBase,
    /// MagicItem コンポーネント (レイアウト +0x18)。
    component: MagicItemComponent,
}

impl MagicItemForm {
    /// 構築する (カレントファイル無し): 基底部分を構築し、
    /// コンポーネントを構築する。
    pub fn new() -> Self {
        Self {
            base: TesFormBase::new(),
            component: MagicItemComponent::new(),
        }
    }

    /// 構築する (カレントファイル付き): 基底部分をカレントファイル
    /// 付きで構築し、コンポーネントを構築する。
    pub fn new_in_current_file(file: &mut CurrentFile, registry: &mut FormRegistry) -> Self {
        Self {
            base: TesFormBase::new_in_current_file(file, registry),
            component: MagicItemComponent::new(),
        }
    }

    /// フォーム基底部分 (レイアウト +0x00)。
    pub fn base(&self) -> &TesFormBase {
        &self.base
    }

    /// MagicItem コンポーネント (レイアウト +0x18)。
    pub fn component(&self) -> &MagicItemComponent {
        &self.component
    }
}

impl Default for MagicItemForm {
    fn default() -> Self {
        Self::new()
    }
}

/// MagicItemObject: フォーム基底部分とコンポーネント (+0x30) の間に
/// 中間基底のフィールド群 (+0x18 から +0x30 まで) を持つフォーム。
/// 中間基底の構築は、3 つの DWORD (+0x18 / +0x1c / +0x20) を 0 にし、
/// 6 つのワード (+0x24 から +0x2e まで) に既定値 0 を入れる。
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct MagicItemObject {
    /// フォーム基底部分 (レイアウト +0x00)。
    base: TesFormBase,
    /// DWORD フィールド (レイアウト +0x18)。構築時は 0。
    field_18: u32,
    /// DWORD フィールド (レイアウト +0x1c)。構築時は 0。
    field_1c: u32,
    /// DWORD フィールド (レイアウト +0x20)。構築時は 0。
    field_20: u32,
    /// 既定ワード列 (レイアウト +0x24 から +0x2e まで)。
    /// 構築時は全て 0。
    default_words: [u16; 6],
    /// MagicItem コンポーネント (レイアウト +0x30)。
    component: MagicItemComponent,
}

impl MagicItemObject {
    /// 構築する (カレントファイル無し): 基底部分を構築し、
    /// 中間フィールドを 0 にし、コンポーネントを構築する。
    pub fn new() -> Self {
        Self {
            base: TesFormBase::new(),
            field_18: 0,
            field_1c: 0,
            field_20: 0,
            default_words: [0; 6],
            component: MagicItemComponent::new(),
        }
    }

    /// 構築する (カレントファイル付き): 基底部分をカレントファイル
    /// 付きで構築し、中間フィールドを 0 にし、コンポーネントを
    /// 構築する。
    pub fn new_in_current_file(file: &mut CurrentFile, registry: &mut FormRegistry) -> Self {
        Self {
            base: TesFormBase::new_in_current_file(file, registry),
            field_18: 0,
            field_1c: 0,
            field_20: 0,
            default_words: [0; 6],
            component: MagicItemComponent::new(),
        }
    }

    /// フォーム基底部分 (レイアウト +0x00)。
    pub fn base(&self) -> &TesFormBase {
        &self.base
    }

    /// DWORD フィールド (レイアウト +0x18)。
    pub fn field_18(&self) -> u32 {
        self.field_18
    }

    /// DWORD フィールド (レイアウト +0x1c)。
    pub fn field_1c(&self) -> u32 {
        self.field_1c
    }

    /// DWORD フィールド (レイアウト +0x20)。
    pub fn field_20(&self) -> u32 {
        self.field_20
    }

    /// 既定ワード列 (レイアウト +0x24 から +0x2e まで)。
    pub fn default_words(&self) -> [u16; 6] {
        self.default_words
    }

    /// MagicItem コンポーネント (レイアウト +0x30)。
    pub fn component(&self) -> &MagicItemComponent {
        &self.component
    }
}

impl Default for MagicItemObject {
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn tes_form_base_construction_stores() {
        // カレントファイル無しの構築: ID は 0 で登録も無い。
        let base = TesFormBase::new();
        assert_eq!(base.form_type(), 0);
        // フラグの初期値 8 が基底構築の判別点。
        assert_eq!(base.flags(), 8);
        assert_eq!(base.form_id(), 0);
        assert_eq!(base.field_10(), 0);
        assert_eq!(base.field_14(), 0);
    }

    #[test]
    fn magic_item_component_construction_zeroes() {
        let component = MagicItemComponent::new();
        assert_eq!(component.name(), 0);
        assert_eq!(component.flags(), 0);
        assert_eq!(component.effects().first_item(), 0);
        assert_eq!(component.effects().next(), 0);
        assert_eq!(component.effects().field_0c(), 0);
    }

    #[test]
    fn magic_item_form_construction() {
        let form = MagicItemForm::new();
        assert_eq!(form.base().form_type(), 0);
        assert_eq!(form.base().flags(), 8);
        assert_eq!(form.base().form_id(), 0);
        assert_eq!(form.base().field_10(), 0);
        assert_eq!(form.base().field_14(), 0);
        assert_eq!(form.component().name(), 0);
        assert_eq!(form.component().flags(), 0);
        assert_eq!(form.component().effects().first_item(), 0);
        assert_eq!(form.component().effects().next(), 0);
        assert_eq!(form.component().effects().field_0c(), 0);
    }

    #[test]
    fn magic_item_object_construction() {
        let object = MagicItemObject::new();
        assert_eq!(object.base().form_type(), 0);
        assert_eq!(object.base().flags(), 8);
        assert_eq!(object.base().form_id(), 0);
        // 中間基底のフィールド群は全て 0。
        assert_eq!(object.field_18(), 0);
        assert_eq!(object.field_1c(), 0);
        assert_eq!(object.field_20(), 0);
        assert_eq!(object.default_words(), [0; 6]);
        assert_eq!(object.component().name(), 0);
        assert_eq!(object.component().flags(), 0);
        assert_eq!(object.component().effects().first_item(), 0);
        assert_eq!(object.component().effects().next(), 0);
        assert_eq!(object.component().effects().field_0c(), 0);
    }

    #[test]
    fn tes_form_base_construction_with_current_file_allocates_id() {
        // カウンタ 0x801 (0x7ff より大) からの割り当て: そのままの ID が
        // 入り、カウンタは次へ進み、登録簿に ID キーで登録される。
        let mut file = CurrentFile::new(0x801, 0, 0, false);
        let mut registry = FormRegistry::new();
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.form_type(), 0);
        assert_eq!(base.flags(), 8);
        assert_eq!(base.form_id(), 0x801);
        assert_eq!(base.field_10(), 0);
        assert_eq!(base.field_14(), 0);
        assert_eq!(file.next_form_id(), 0x802);
        assert_eq!(registry.lookup(0x801), Some(base));
        assert_eq!(registry.registered_count(), 1);
    }

    #[test]
    fn tes_form_base_construction_low_id_becomes_800() {
        // 割り当て ID が 0x7ff 以下の場合は 0x800 に置き換わり、
        // 登録も 0x800 で行われる。
        let mut file = CurrentFile::new(5, 0, 0, false);
        let mut registry = FormRegistry::new();
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.form_id(), 0x800);
        assert_eq!(file.next_form_id(), 6);
        assert!(!registry.is_registered(5));
        assert_eq!(registry.lookup(0x800), Some(base));
        assert_eq!(registry.registered_count(), 1);
    }

    #[test]
    fn tes_form_base_construction_zero_counter_becomes_800() {
        // カウンタ 0 から割り当てられた ID 0 も、0x7ff 以下の範囲なので
        // 0x800 に置き換わり、ID 0 のままにはならない。
        let mut file = CurrentFile::new(0, 0, 0, false);
        let mut registry = FormRegistry::new();
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.form_id(), 0x800);
        assert_eq!(file.next_form_id(), 1);
        assert_eq!(registry.lookup(0x800), Some(base));
        assert_eq!(registry.registered_count(), 1);
    }

    #[test]
    fn tes_form_base_construction_skips_used_ids() {
        // 登録簿にある ID と、登録簿以外で使用中の ID は割り当てで
        // 飛ばされる。
        let mut file = CurrentFile::new(0x900, 0, 0, false);
        let mut registry = FormRegistry::new();
        let first = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(first.form_id(), 0x900);
        assert_eq!(file.next_form_id(), 0x901);
        registry.reserve_id(0x901);
        let second = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(second.form_id(), 0x902);
        assert_eq!(file.next_form_id(), 0x903);
        assert_eq!(registry.lookup(0x900), Some(first));
        assert_eq!(registry.lookup(0x902), Some(second));
        assert_eq!(registry.registered_count(), 2);
    }

    #[test]
    fn tes_form_base_construction_counter_wraps_on_success() {
        // 空き ID 0x7ffffe の割り当てに成功すると、カウンタの次の値は
        // 下位 24 ビットが 0x7fffff に達するため 0x800 へ巻き戻る
        // (上位バイトは 0 のまま)。
        let mut file = CurrentFile::new(0x007f_fffe, 0, 0, false);
        let mut registry = FormRegistry::new();
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.form_id(), 0x007f_fffe);
        assert_eq!(file.next_form_id(), 0x800);
        assert_eq!(registry.lookup(0x007f_fffe), Some(base));
    }

    #[test]
    fn tes_form_base_construction_counter_wraps_on_skip() {
        // 使用中の ID を飛ばす際のカウンタ前進でも同じ巻き戻しが起き、
        // 巻き戻った先の 0x800 が次の割り当て ID になる。
        let mut registry = FormRegistry::new();
        let mut first_file = CurrentFile::new(0x007f_fffe, 0, 0, false);
        let first = TesFormBase::new_in_current_file(&mut first_file, &mut registry);
        assert_eq!(first.form_id(), 0x007f_fffe);
        let mut file = CurrentFile::new(0x007f_fffe, 0, 0, false);
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.form_id(), 0x800);
        assert_eq!(file.next_form_id(), 0x801);
        assert_eq!(registry.lookup(0x800), Some(base));
    }

    #[test]
    fn tes_form_base_construction_compiling_file_keeps_zero_id() {
        // コンパイル中フラグが立っているファイルでは、ID 割り当ても
        // エントリ登録も登録簿への登録も行われず、カウンタも動かない。
        let mut file = CurrentFile::new(5, 0x1000, 0, true);
        let mut registry = FormRegistry::new();
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.form_id(), 0);
        assert_eq!(base.field_10(), 0);
        assert_eq!(base.field_14(), 0);
        assert_eq!(file.next_form_id(), 5);
        assert_eq!(registry.registered_count(), 0);
    }

    #[test]
    fn tes_form_base_construction_registers_file_list_entry() {
        // エントリの連鎖が無い場合は生値が、連鎖がある場合は解決値が
        // +0x10 に入る。エントリが無い場合は 0 のまま。
        let mut registry = FormRegistry::new();
        let mut file = CurrentFile::new(0x801, 0x1000, 0, false);
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.field_10(), 0x1000);
        assert_eq!(base.field_14(), 0);

        let mut file = CurrentFile::new(0x801, 0x1000, 0x2000, false);
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.field_10(), 0x2000);
        assert_eq!(base.field_14(), 0);

        let mut file = CurrentFile::new(0x801, 0, 0, false);
        let base = TesFormBase::new_in_current_file(&mut file, &mut registry);
        assert_eq!(base.field_10(), 0);
        assert_eq!(base.field_14(), 0);
    }

    #[test]
    fn magic_item_form_construction_with_current_file() {
        let mut file = CurrentFile::new(0x801, 0, 0, false);
        let mut registry = FormRegistry::new();
        let form = MagicItemForm::new_in_current_file(&mut file, &mut registry);
        assert_eq!(form.base().form_id(), 0x801);
        assert_eq!(form.base().flags(), 8);
        assert_eq!(registry.lookup(0x801), Some(*form.base()));
        assert_eq!(form.component().name(), 0);
        assert_eq!(form.component().flags(), 0);
        assert_eq!(form.component().effects().first_item(), 0);
        assert_eq!(form.component().effects().next(), 0);
        assert_eq!(form.component().effects().field_0c(), 0);
    }

    #[test]
    fn magic_item_object_construction_with_current_file() {
        let mut file = CurrentFile::new(5, 0, 0, false);
        let mut registry = FormRegistry::new();
        let object = MagicItemObject::new_in_current_file(&mut file, &mut registry);
        // 低い割り当て ID は基底構築の中で 0x800 に置き換わる。
        assert_eq!(object.base().form_id(), 0x800);
        assert_eq!(registry.lookup(0x800), Some(*object.base()));
        assert_eq!(object.field_18(), 0);
        assert_eq!(object.field_1c(), 0);
        assert_eq!(object.field_20(), 0);
        assert_eq!(object.default_words(), [0; 6]);
        assert_eq!(object.component().name(), 0);
        assert_eq!(object.component().flags(), 0);
        assert_eq!(object.component().effects().first_item(), 0);
    }
}

#[cfg(test)]
mod tes_form_dtor_tests {
    use super::*;
    use std::sync::Mutex;

    static EVENTS: Mutex<Vec<&'static str>> = Mutex::new(Vec::new());
    static DRAIN_HEADS: Mutex<Vec<usize>> = Mutex::new(Vec::new());
    static MAP_ARGS: Mutex<Vec<u32>> = Mutex::new(Vec::new());
    static COUNTER_REACHES_ZERO: Mutex<bool> = Mutex::new(false);
    static TEST_LOCK: Mutex<()> = Mutex::new(());

    fn record(event: &'static str) {
        EVENTS.lock().unwrap().push(event);
    }

    fn hook_pre_teardown(_state: *mut TesFormBase) {
        record("pre_teardown");
    }
    fn hook_drain_list_head(head: *mut u8) {
        record("drain");
        DRAIN_HEADS.lock().unwrap().push(head as usize);
    }
    fn hook_remove_from_form_map(_state: *mut TesFormBase, arg: u32) {
        record("remove_map");
        MAP_ARGS.lock().unwrap().push(arg);
    }
    fn hook_remove_followup(_state: *mut TesFormBase) {
        record("remove_followup");
    }
    fn hook_remove_secondary(_state: *mut TesFormBase) {
        record("remove_secondary");
    }
    fn hook_decrement_counter() -> bool {
        record("counter_dec");
        *COUNTER_REACHES_ZERO.lock().unwrap()
    }
    fn hook_counter_zero() {
        record("counter_zero");
    }

    fn hooks() -> TesFormTeardownHooks {
        TesFormTeardownHooks {
            pre_teardown: hook_pre_teardown,
            drain_list_head: hook_drain_list_head,
            remove_from_form_map: hook_remove_from_form_map,
            remove_from_form_map_followup: hook_remove_followup,
            remove_secondary: hook_remove_secondary,
            decrement_global_counter: hook_decrement_counter,
            counter_reached_zero: hook_counter_zero,
        }
    }

    fn reset(counter_reaches_zero: bool) {
        EVENTS.lock().unwrap().clear();
        DRAIN_HEADS.lock().unwrap().clear();
        MAP_ARGS.lock().unwrap().clear();
        *COUNTER_REACHES_ZERO.lock().unwrap() = counter_reaches_zero;
    }

    fn events() -> Vec<&'static str> {
        EVENTS.lock().unwrap().clone()
    }

    /// 原典レイアウトのブロック (0x18 バイト) を用意し、フラグを
    /// +0x08 に、リスト先頭の 2 ワードを +0x10 / +0x14 に書く。
    fn make_block(flags: u32) -> (Vec<u8>, *mut TesFormBase) {
        let mut block = vec![0_u8; 0x18];
        let base = block.as_mut_ptr();
        unsafe {
            (base.add(0x08) as *mut u32).write(flags);
            (base.add(0x10) as *mut u32).write(0x1111);
            (base.add(0x14) as *mut u32).write(0x2222);
        }
        let state = base as *mut TesFormBase;
        (block, state)
    }

    #[test]
    fn destroy_full_order_both_drains_on_the_same_head() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset(true);
        let (_block, state) = make_block(0);
        let base_addr = state as usize;
        unsafe {
            (*state).destroy(0xdbd194, true, true, &hooks());
        }
        // 事前破棄が最初の排出より前に来て、カウンタ到達フックが
        // 2 回目の排出より前に来る、全手順の順序。
        assert_eq!(
            events(),
            vec![
                "pre_teardown",
                "drain",
                "remove_map",
                "remove_followup",
                "remove_secondary",
                "counter_dec",
                "counter_zero",
                "drain",
            ]
        );
        // 2 回の排出はどちらも同じ先頭アドレス (+0x10) を受ける。
        assert_eq!(
            *DRAIN_HEADS.lock().unwrap(),
            vec![base_addr + 0x10, base_addr + 0x10]
        );
        // マップ除去の引数は原典どおり 0。
        assert_eq!(*MAP_ARGS.lock().unwrap(), vec![0]);
        unsafe {
            // テーブルワードが +0x00 に書き戻されている。
            assert_eq!((base_addr as *const u32).read(), 0xdbd194);
        }
    }

    #[test]
    fn destroy_bit14_set_suppresses_map_groups_but_not_drains_or_counter() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset(false);
        let (_block, state) = make_block(1 << 14);
        unsafe {
            (*state).destroy(0xdbd194, true, true, &hooks());
        }
        // ビット 14 で 2 つの除去群だけが抑えられ、排出とカウンタ
        // は通常どおり走る。
        assert_eq!(
            events(),
            vec!["pre_teardown", "drain", "counter_dec", "drain"]
        );
        assert_eq!(DRAIN_HEADS.lock().unwrap().len(), 2);
        assert!(MAP_ARGS.lock().unwrap().is_empty());
    }

    #[test]
    fn destroy_counter_reaching_nonzero_skips_the_zero_hook() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset(false);
        let (_block, state) = make_block(0);
        unsafe {
            (*state).destroy(0xdbd194, false, false, &hooks());
        }
        // グローバルがどちらも無ければ除去は無く、カウンタが 0 に
        // 届かなければ到達フックも無い。
        assert_eq!(
            events(),
            vec!["pre_teardown", "drain", "counter_dec", "drain"]
        );
    }

    #[test]
    fn destroy_counter_reaching_zero_fires_the_zero_hook() {
        let _serial = TEST_LOCK.lock().unwrap_or_else(|p| p.into_inner());
        reset(true);
        let (_block, state) = make_block(0);
        unsafe {
            (*state).destroy(0xdbd194, false, false, &hooks());
        }
        assert_eq!(
            events(),
            vec!["pre_teardown", "drain", "counter_dec", "counter_zero", "drain"]
        );
    }
}
