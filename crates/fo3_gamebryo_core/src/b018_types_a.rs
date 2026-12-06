//! 型宣言ブロック由来の構築・破棄・所有者初期化の下書き。
//! トレースが型宣言主体の行では、実際に本文のある構築子・破棄子・
//! 参照カウント操作だけを着地し、宣言のみの部分はシームとして明示する。

/// 20 個のゼロ初期化フィールドを持つブロック。
#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub struct ZeroBlock20 {
    /// オフセット 0x50 から 0x9c まで 4 バイト間隔のフィールド群。
    pub fields: [i32; 20],
}

/// 束縛アイテム効果のモデル。基底構築へ 3 引数を渡し、追加フィールドを初期化する。
#[derive(Debug, Clone, PartialEq)]
pub struct BoundItemEffect {
    /// 基底へ渡した 3 引数のトークン。
    pub base_args: (u64, u64, u64),
    /// 0 で初期化されるフィールド（0x4c 相当）。
    pub field_4c: u32,
    /// ゼロブロック。
    pub block: ZeroBlock20,
    /// 0.0 で初期化される浮動小数フィールド。
    pub float_a0: f32,
    /// 0 で初期化されるバイト群（5 個）。
    pub bytes_a4: [u8; 5],
}

impl BoundItemEffect {
    /// 構築: 基底へ (a, b, c) を渡し、field_4c=0、ブロックは全ゼロ、
    /// float は 0.0、バイト群は全 0 の順で初期化する。
    pub fn new(a: u64, b: u64, c: u64) -> Self {
        Self {
            base_args: (a, b, c),
            field_4c: 0,
            block: ZeroBlock20::default(),
            float_a0: 0.0,
            bytes_a4: [0; 5],
        }
    }
}

/// 参照カウント付きオブジェクトのモデル。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct RefCounted {
    /// 参照カウント。
    pub refs: i32,
}

impl RefCounted {
    /// 参照を 1 減らし、0 になったら削除シームを呼ぶ。
    /// 戻り値: 削除シームが呼ばれたか。
    pub fn dec_ref(&mut self, delete_this: &mut dyn FnMut()) -> bool {
        self.refs -= 1;
        if self.refs == 0 {
            delete_this();
            return true;
        }
        false
    }
}

/// 参照ポインタの破棄。保持先があれば参照カウントを減らす（0 で削除シーム）。
pub fn destroy_ref_pointer(target: Option<&mut RefCounted>, delete_this: &mut dyn FnMut()) -> bool {
    match target {
        Some(t) => t.dec_ref(delete_this),
        None => false,
    }
}

/// 固定文字列のモデル。構築時は大域文字列表への追加シームでデータトークンを得て、
/// 破棄時は空文字列トークンでなければ参照カウント領域を 1 減らす。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct FixedString {
    /// データトークン。
    pub data: u64,
}

/// 空文字列のトークン（シーム側の定数モデル）。
pub const EMPTY_STRING_TOKEN: u64 = 0;

impl FixedString {
    /// 構築: 文字列表シームへ渡してトークンを得る。
    pub fn new(text: &str, add_string: &mut dyn FnMut(&str) -> u64) -> Self {
        Self { data: add_string(text) }
    }

    /// 破棄: 空文字列トークンでなければ、データの 2 ワード前のカウンタを 1 減らす
    /// という操作をシームへ記録する。
    pub fn destroy(&self, events: &mut Vec<String>) {
        if self.data != EMPTY_STRING_TOKEN {
            events.push("decrement_string_refcount".into());
        }
    }
}

/// 名前所有者の初期化。名前保持者があれば固定文字列 "MagicAreaDisplay" を付けて
/// 名前付きオブジェクトを得て、その管理者があれば解放シームを呼ぶ。
/// 戻り値: 解放シームまで到達したか。
pub fn init_name_owner(
    has_holder: bool,
    attach_result_manager: Option<bool>,
    events: &mut Vec<String>,
) -> bool {
    events.push("get_name_holder".into());
    if !has_holder {
        return false;
    }
    events.push("attach_name:MagicAreaDisplay".into());
    match attach_result_manager {
        None => false,
        Some(false) => false,
        Some(true) => {
            events.push("release_name".into());
            true
        }
    }
}

/// 配置 new / delete のヒープシームモデル。
/// new はヒープシームへサイズを渡し、delete は解放シームへポインタトークンを渡す。
pub fn heap_new(size: u32, heap_alloc: &mut dyn FnMut(u32) -> u64) -> u64 {
    heap_alloc(size)
}
/// ヒープ解放シーム。
pub fn heap_delete(token: u64, heap_free: &mut dyn FnMut(u64)) {
    heap_free(token);
}

/// フォーム駆動オブジェクトの構築結果。
#[derive(Debug, Clone, PartialEq)]
pub struct FormDrivenObject {
    /// 初期化リストで設定される浮動小数（0.0）。
    pub field_88: f32,
    /// フォームトークン。
    pub form_token: u64,
    /// 引数 a。
    pub arg_a: i32,
    /// 引数 b。
    pub arg_b: i32,
    /// 引数 c。
    pub arg_c: i32,
    /// 時計シームから得た時刻値。
    pub clock_value: f32,
    /// 0.0 で初期化される 2 フィールド（84, 80 の順に代入）。
    pub field_84: f32,
    /// field_84 と対のフィールド。
    pub field_80: f32,
    /// 子オブジェクトが生成されたか。
    pub child_created: bool,
}

/// フォーム駆動オブジェクトを構築する。初期化リストの後、時計値の取得、
/// 2 フィールドのゼロ代入、子生成シーム、位置設定シーム、回転設定シームの順。
/// フォームにデータがあれば 2 つの設定シームを追加で呼ぶ。
pub fn construct_form_driven(
    form_token: u64,
    a: i32,
    b: i32,
    c: i32,
    clock: &mut dyn FnMut() -> f32,
    form_data_value: Option<i32>,
    counter_value: i32,
    events: &mut Vec<String>,
) -> FormDrivenObject {
    let clock_value = clock();
    events.push("create_child".into());
    events.push("set_position".into());
    events.push("set_rotation".into());
    if form_data_value.is_some() {
        events.push("apply_form_value".into());
        events.push(format!("apply_counter:{counter_value}"));
    }
    FormDrivenObject {
        field_88: 0.0,
        form_token,
        arg_a: a,
        arg_b: b,
        arg_c: c,
        clock_value,
        field_84: 0.0,
        field_80: 0.0,
        child_created: true,
    }
}

/// エントリの有効判定: フラグの bit1。
pub fn entry_valid(flags: u32) -> bool {
    (flags >> 1) & 1 == 1
}

/// 所有者の構築。初期化シームへ 3 引数を渡し、テーブルを設定し、
/// 供給元データの種別に対応するテーブルエントリが有効なら供給値、
/// 無効なら -1 を値とする。
pub fn construct_owner(
    source_value: i32,
    source_type_index: usize,
    valid_table: &[bool],
    events: &mut Vec<String>,
) -> i32 {
    events.push("init_base".into());
    events.push("set_table".into());
    let valid = valid_table.get(source_type_index).copied().unwrap_or(false);
    if valid { source_value } else { -1 }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn bound_item_effect_defaults() {
        let e = BoundItemEffect::new(1, 2, 3);
        assert_eq!(e.field_4c, 0);
        assert_eq!(e.block.fields, [0; 20]);
        assert_eq!(e.bytes_a4, [0; 5]);
    }

    #[test]
    fn refcount_deletes_at_zero() {
        let mut r = RefCounted { refs: 1 };
        let mut called = false;
        assert!(r.dec_ref(&mut || called = true));
        assert!(called);
        let mut r2 = RefCounted { refs: 2 };
        assert!(!r2.dec_ref(&mut || {}));
        assert_eq!(r2.refs, 1);
    }

    #[test]
    fn fixed_string_destroy_skips_empty() {
        let mut ev = Vec::new();
        FixedString { data: 0 }.destroy(&mut ev);
        assert!(ev.is_empty());
        FixedString { data: 5 }.destroy(&mut ev);
        assert_eq!(ev.len(), 1);
    }

    #[test]
    fn name_owner_flow() {
        let mut ev = Vec::new();
        assert!(!init_name_owner(false, None, &mut ev));
        assert!(init_name_owner(true, Some(true), &mut ev));
        assert!(!init_name_owner(true, Some(false), &mut ev));
    }

    #[test]
    fn owner_value_valid_or_minus_one() {
        let mut ev = Vec::new();
        assert_eq!(construct_owner(42, 0, &[true], &mut ev), 42);
        assert_eq!(construct_owner(42, 0, &[false], &mut ev), -1);
        assert!(entry_valid(0b10));
        assert!(!entry_valid(0b01));
    }
}
