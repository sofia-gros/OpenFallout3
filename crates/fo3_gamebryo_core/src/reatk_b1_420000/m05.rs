//! m05: アドレス取得・スロット転送・局所ディスパッチ・値ディスパッチ・
//! 各種コンストラクタの下書き群。
//! 配置先: crates/fo3_gamebryo_core/src/reatk_b1_420000/m05.rs

#[cfg(test)]
#[path = "m05_tests.rs"]
mod tests;

// ================= 0x004241e0 =================

/// 自身の +4 フィールドアドレス、無ければ共有 null スロット（0x004241e0）。
///
/// トレース: this があれば this+4 を返す。無ければ大域スロットへ 0 を
/// 書き、そのアドレス（定数シーム）を返す。
pub fn field_or_null_slot(this_id: u32, null_slot: &mut u32, null_slot_addr: u32) -> u32 {
    if this_id != 0 {
        return this_id + 4;
    }
    *null_slot = 0;
    null_slot_addr
}

// ================= 0x004243d0 =================

/// メンバへのポインタを仮想スロットへ渡す（0x004243d0）。
///
/// トレース: 保持オブジェクト（+0x34）があればその +0x0C メンバの
/// アドレス、無ければ 0 を、仮想呼び出しシームへ渡す。
pub fn call_member_slot(obj34: u32, call: &mut dyn FnMut(u32)) {
    let p = if obj34 != 0 { obj34 + 0x0C } else { 0 };
    call(p);
}

// ================= 0x00424410 =================

/// +0x30 の呼び出し可能フィールドを呼ぶ（0x00424410）。実体はシーム。
pub fn call_field_callable(call: &mut dyn FnMut()) {
    call();
}

// ================= 0x00424420 =================

/// ディスパッチデータ（+0x00 内部 id、各フィールド）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DispatchData {
    /// 内部オブジェクト id。
    pub inner: u32,
    /// +0x04。
    pub f04: i32,
    /// +0x08。
    pub f08: i32,
    /// +0x0C。
    pub f0c: i32,
    /// +0x10。
    pub f10: i32,
    /// +0x14。
    pub f14: i32,
    /// +0x18。
    pub f18: i32,
}

/// 内部オブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DispatchInner {
    /// +0x0C。
    pub f0c: i32,
}

/// 局所構造体。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DispatchLocal {
    /// +0x00。
    pub f00: i32,
    /// +0x04（オブジェクト id）。
    pub f04: u32,
    /// +0x08。
    pub f08: i32,
}

/// 局所構造体を使うディスパッチ（0x00424420）。
///
/// トレース: 内部オブジェクトへ生成（シーム、引数 1）を依頼し、結果が
/// 無ければ戻る。局所構造体を初期化（シーム）し、+0x08 へ内部の +0x0C、
/// +0x04 へ生成物、+0x00 へ 0 を書く。処理本体（シーム）へデータの
/// +0x04, +0x08, +0x0C, 局所, +0x14, +0x18, +0x10 の順で渡す。最後に
/// 局所の +0x04 が残っていればその仮想スロット 0（シーム、引数 1）を呼ぶ。
#[allow(clippy::too_many_arguments)]
pub fn dispatch_with_local(
    data: &DispatchData,
    inners: &[DispatchInner],
    create: &mut dyn FnMut(i32) -> u32,
    init_local: &mut dyn FnMut(&mut DispatchLocal),
    process: &mut dyn FnMut(i32, i32, i32, &mut DispatchLocal, i32, i32, i32),
    call_vf00: &mut dyn FnMut(u32, i32),
) {
    let object = create(1);
    if object == 0 {
        return;
    }
    let mut local = DispatchLocal::default();
    init_local(&mut local);
    let inner = &inners[(data.inner - 1) as usize];
    local.f08 = inner.f0c;
    local.f04 = object;
    local.f00 = 0;
    process(data.f04, data.f08, data.f0c, &mut local, data.f14, data.f18, data.f10);
    if local.f04 != 0 {
        call_vf00(local.f04, 1);
    }
}

// ================= 0x004246b0 =================

/// 第 1 引数の見え方。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Param1View {
    /// 自身の id（ポインタ値）。
    pub id: u32,
    /// +0x04 のバイト。
    pub field04: u8,
}

/// 第 2 引数の見え方。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Param2View {
    /// +0x1C（第 1 引数と比較される）。
    pub field1c: u32,
}

/// 値ディスパッチのシーム群（0x004246b0 の外部呼び出し）。
pub trait DispatchSeams {
    /// 第 2 引数側の結果取得。
    fn param2_result(&mut self) -> i32;
    /// 第 1 引数の '(' 分岐の結果取得。
    fn param1_paren_result(&mut self) -> i32;
    /// 第 1 の型変換。
    fn cast_first(&mut self, p1: u32) -> u32;
    /// 第 2 の型変換。
    fn cast_second(&mut self, p1: u32, off: u32) -> u32;
    /// 第 2 引数の内部オブジェクト取得。
    fn param2_inner(&mut self) -> u32;
    /// オブジェクトの +0x04 バイト。
    fn obj_field04(&mut self, obj: u32) -> u8;
    /// オブジェクトの値取得。
    fn obj_value(&mut self, obj: u32) -> i32;
    /// 第 2 変換結果と値の結合。
    fn second_combine(&mut self, second: u32, value: i32) -> i32;
}

/// 値ディスパッチ（0x004246b0）。
///
/// トレース: 第 2 引数があり、その +0x1C が第 1 引数と一致すれば
/// 第 2 引数側の結果を返す。第 1 引数があり +0x04 が '(' なら第 1
/// 引数側の結果を返す。次に第 1 変換（シーム）を行い、結果が
/// 非ゼロならそれを返す。0 なら第 2 変換（シーム、オフセットは
/// その 0）を行い、成功すれば、第 2 引数の内部オブジェクトが
/// '*' 型のときだけその値（シーム）を使い、結合結果（シーム）を返す。
/// すべて失敗すれば第 1 変換の 0 を返す。
pub fn dispatch_value(p1: Option<&Param1View>, p2: Option<&Param2View>, seams: &mut dyn DispatchSeams) -> i32 {
    let p1_id0 = p1.map(|v| v.id).unwrap_or(0);
    if let Some(p2v) = p2 {
        if p2v.field1c == p1_id0 {
            return seams.param2_result();
        }
    }
    if let Some(p1v) = p1 {
        if p1v.field04 == b'(' {
            return seams.param1_paren_result();
        }
    }
    let p1_id = p1.map(|v| v.id).unwrap_or(0);
    let result = seams.cast_first(p1_id);
    if result == 0 {
        let second = seams.cast_second(p1_id, result);
        if second != 0 {
            let mut value = 0i32;
            if p2.is_some() {
                let object = seams.param2_inner();
                if object != 0 && seams.obj_field04(object) == b'*' {
                    value = seams.obj_value(object);
                }
            }
            return seams.second_combine(second, value);
        }
    }
    result as i32
}

// ================= 0x00424780 =================

/// 大域データ経由の対象値（0x00424780）。
///
/// トレース: 大域セルのデータが指す対象のスロット 10 の戻り値
/// （シームで得た値）に、データのオフセットを加えて返す。
pub fn global_target_value(slot10_value: i32, offset: i32) -> i32 {
    slot10_value + offset
}

// ================= 0x00424890 =================

/// +0xA0 フィールドを持つオブジェクト。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct FieldA0 {
    /// +0xA0 の値。
    pub field_a0: i32,
}

/// 正値チェック（0x00424890）: オブジェクトがあり +0xA0 が正なら 1、 else 0。
pub fn check_positive_field(obj: Option<&FieldA0>) -> u8 {
    if let Some(o) = obj {
        if o.field_a0 > 0 {
            return 1;
        }
    }
    0
}

// ================= 0x00424c00 =================

/// ハッシュワードのコンストラクタ対象。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct HashWord {
    /// 仮想テーブルタグ（定数シームの値）。
    pub vtable_tag: u32,
    /// +0x10 の 64 ビットワード。
    pub word: i64,
}

impl HashWord {
    /// コンストラクタ（0x00424c00）。
    ///
    /// トレース: 仮想テーブルを設定（タグは定数シーム）し、ハッシュ
    /// （シーム、引数はバイト値と種 0x10000）の結果に、既存ワードへ
    /// 0xffffffffff00ffff を AND したものを加え、+0x10 へ書き戻す。
    pub fn new(byte: u8, vtable_tag: u32, initial_word: i64, hash: &mut dyn FnMut(i64, i64) -> i64) -> Self {
        let sum = hash(byte as i64, 0x10000) + (initial_word & (0xffff_ffff_ff00_ffffu64 as i64));
        HashWord { vtable_tag, word: sum }
    }
}

// ================= 0x00424ee0 =================

/// 対象への問い合わせ転送（0x00424ee0）: 対象があれば問い合わせ（シーム）、無ければ false。
pub fn query_target(target: Option<u32>, query: &mut dyn FnMut() -> bool) -> bool {
    if target.is_some() {
        return query();
    }
    false
}

// ================= 0x004250d0 =================

/// 名前付き参照エントリ。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct NamedRefEntry {
    /// 名前（確保された文字列バッファの内容）。
    pub name: String,
    /// 参照 id。
    pub refr: u32,
    /// +0x04。
    pub field_04: i32,
    /// +0x08。
    pub field_08: i32,
}

impl NamedRefEntry {
    /// コンストラクタ（0x004250d0）。
    ///
    /// トレース: 名前の長さ+1 を確保（シームへサイズを通知）して文字列を
    /// 複写し、参照を設定し、+0x04 と +0x08 へ 0 を書く（この順序）。
    pub fn new(name: &str, refr: u32, alloc: &mut dyn FnMut(usize)) -> Self {
        let length = name.len() + 1;
        alloc(length);
        NamedRefEntry { name: name.to_string(), refr, field_04: 0, field_08: 0 }
    }
}
