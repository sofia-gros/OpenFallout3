//! B021 ドラフト: 可鍛制約データ。
//!
//! 根拠はステップ1監査台帳の要素トレース。本文が宣言のみの行は
//! 原典ユニットで読み直した。未接続の呼び先は名前つきシームとして
//! 受け取り、意味を発明しない。

/// 在庫アクションのグローバル状態（台帳 G280:2）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct InventoryGlobals {
    /// 選択元トークン（0 は未設定）
    pub selected_source: usize,
    /// ハンドラ表の基底トークン
    pub handler_table_base: usize,
}

/// メモリ読み出しシーム（台帳 G280:2）。
pub struct InventorySeams {
    /// アドレスからポインタを読む
    pub read_ptr: fn(usize) -> usize,
    /// アドレスから整数を読む
    pub read_i32: fn(usize) -> i32,
    /// ハンドラ呼び出し（選択値、アイテム）
    pub call_handler: fn(usize, i32, i32) -> i32,
}

/// 在庫アクションの転送（台帳 G280:2）— 部分着地。
/// 選択元が設定されているときだけ、表 +0x174 のハンドラを
/// 選択元 +0x60 の値とアイテムで呼ぶ。未設定時は原典が戻り値を
/// 定めずに終わる（未定義）ため、その経路は対象外として 0 を返す
/// 仮置きに留め、呼び出しは行わない。
pub fn dispatch_inventory_action(
    globals: &InventoryGlobals,
    seams: &InventorySeams,
    item: i32,
) -> i32 {
    if globals.selected_source != 0 {
        let handler = (seams.read_ptr)(globals.handler_table_base + 0x174);
        let selected = (seams.read_i32)(globals.selected_source + 0x60);
        return (seams.call_handler)(handler, selected, item);
    }
    0
}

/// 可鍛制約のランタイム状態（台帳 G280:4）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct MalleableRuntime {
    /// 接触法線トークン（0 はなし）
    pub normal: usize,
}

/// 接触法線の設定（台帳 G280:4）。
/// ランタイムが存在するときだけ、新しい法線の参照を保持し、
/// 旧法線の参照を解放してから差し替える。呼び出し側で
/// 「自身なし」「ランタイムなし」の場合は何もしない。
pub fn set_contact_normal(
    runtime: Option<&mut MalleableRuntime>,
    new_normal: usize,
    retain: fn(usize),
    release: fn(usize),
) {
    let runtime = match runtime {
        Some(r) => r,
        None => return,
    };
    if new_normal != 0 {
        retain(new_normal);
    }
    let old = runtime.normal;
    if old != 0 {
        release(old);
    }
    runtime.normal = new_normal;
}

/// ディスパッチ引数（台帳 G280:5）。
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct DispatchArg {
    /// データトークン
    pub data: usize,
    /// 要素数
    pub element_count: i32,
}

/// ディスパッチ先のビュー（台帳 G280:5）。
pub trait DispatchTarget {
    /// 15 番仮想呼び出し。
    fn virtual15(&self, arg: &mut DispatchArg);
}

/// 引数ディスパッチの所有者（台帳 G280:5）。
pub struct DispatchOwner<'a> {
    /// ディスパッチ先
    pub target: &'a dyn DispatchTarget,
    /// オフセット 0x10 のフラグバイトのトークン
    pub flag_byte_token: usize,
}

/// 引数のディスパッチ（台帳 G280:5）。
/// 先へ引数を渡してから、引数のデータへ自身 +0x10 のトークンを、
/// 要素数へ 12 を書く。
pub fn dispatch_arg(owner: &DispatchOwner, arg: &mut DispatchArg) {
    owner.target.virtual15(arg);
    arg.data = owner.flag_byte_token;
    arg.element_count = 12;
}

/// 96 バイトの制約バッファ（台帳 G280:7）。
/// オフセット 0x20 だけが実数で、他は整数ワード。
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct ConstraintBuffer96 {
    /// ワード列（24 ワード）
    pub words: [i32; 24],
    /// オフセット 0x20 の実数
    pub spring_value: f32,
}

/// アトム種別（台帳 G280:7）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum AtomKind {
    /// 接触アトム
    Contact,
    /// その他
    Other,
}

/// 制約情報（台帳 G280:7）。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ConstraintInfo {
    /// アトムトークン
    pub atom: usize,
    /// アトム種別
    pub kind: AtomKind,
    /// オフセット 0x14 の値
    pub field_at_0x14: i32,
}

/// 制約データのビュー（台帳 G280:7）。
pub trait ConstraintDataView {
    /// 制約情報を得る（0x2c 番仮想呼び出し相当）。
    fn get_info(&self) -> ConstraintInfo;
}

/// バネバッファ処理のシーム（台帳 G280:7）。
pub struct SpringBufferSeams {
    /// 接触アトム経路（アトム、バッファ、フラグ true、引数2）
    pub contact_path: fn(usize, &ConstraintBuffer96, bool, i32),
    /// その他経路（アトム、情報の第2値、バッファ、引数2）
    pub other_path: fn(usize, i32, &ConstraintBuffer96, i32),
}

/// バネ強度つきバッファの構築と転送（台帳 G280:7）。
/// バッファをコピーし、コピーの実数をバネ強度で割り増ししてから
/// 制約情報を取り、アトム種別で経路を選ぶ。
pub fn build_and_dispatch_spring_buffer(
    data: &dyn ConstraintDataView,
    seams: &SpringBufferSeams,
    src: &ConstraintBuffer96,
    spring_strength: f32,
    param2: i32,
) {
    let mut buf = *src;
    buf.spring_value = spring_strength * buf.spring_value;
    let info = data.get_info();
    if info.kind == AtomKind::Contact {
        (seams.contact_path)(info.atom, &buf, true, param2);
    } else {
        (seams.other_path)(info.atom, info.field_at_0x14, &buf, param2);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn contact_normal_swap() {
        let mut runtime = MalleableRuntime { normal: 10 };
        set_contact_normal(Some(&mut runtime), 20, |_t| {}, |_t| {});
        assert_eq!(runtime.normal, 20);
        set_contact_normal(None, 20, |_t| {}, |_t| {});
    }

    struct Target;
    impl DispatchTarget for Target {
        fn virtual15(&self, _arg: &mut DispatchArg) {}
    }

    #[test]
    fn dispatch_arg_writes() {
        let owner = DispatchOwner { target: &Target, flag_byte_token: 0x55 };
        let mut arg = DispatchArg::default();
        dispatch_arg(&owner, &mut arg);
        assert_eq!(arg.data, 0x55);
        assert_eq!(arg.element_count, 12);
    }

    struct Data;
    impl ConstraintDataView for Data {
        fn get_info(&self) -> ConstraintInfo {
            ConstraintInfo { atom: 7, kind: AtomKind::Other, field_at_0x14: 3 }
        }
    }

    thread_local! {
        static SEEN: std::cell::Cell<f32> = const { std::cell::Cell::new(0.0) };
    }

    #[test]
    fn spring_buffer_scales() {
        let seams = SpringBufferSeams {
            contact_path: |_a, _b, _f, _p| {},
            other_path: |_a, _v, b, _p| SEEN.with(|s| s.set(b.spring_value)),
        };
        let src = ConstraintBuffer96 { words: [0; 24], spring_value: 2.0 };
        build_and_dispatch_spring_buffer(&Data, &seams, &src, 3.0, 0);
        assert_eq!(SEEN.with(|s| s.get()), 6.0);
        assert_eq!(src.spring_value, 2.0);
    }

    #[test]
    fn inventory_absent_returns_zero() {
        let globals = InventoryGlobals { selected_source: 0, handler_table_base: 0 };
        let seams = InventorySeams {
            read_ptr: |_a| 0,
            read_i32: |_a| 0,
            call_handler: |_h, _s, _i| 99,
        };
        assert_eq!(dispatch_inventory_action(&globals, &seams, 5), 0);
    }
}
