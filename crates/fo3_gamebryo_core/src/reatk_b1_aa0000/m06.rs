//! 第一群その6: データ比較・放射更新・自己登録・名前比較・文脈つき生成。
//! 未同定の呼び先は seam として受け取る。

/// 0x00ab0e80: 生成し、固定の大域文字列値で名前設定 seam を呼び、生成物を返す。
pub fn create_named_fixed_d(
    fixed_name: u32,
    create: &mut dyn FnMut() -> u32,
    set_name: &mut dyn FnMut(u32),
) -> u32 {
    let obj = create();
    set_name(fixed_name);
    obj
}

/// 比較対象データ（0x00ab4ba0）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct DataCmp {
    pub field5c: i32,
    pub field60: u16,
}

impl DataCmp {
    /// 0x00ab4ba0: 基底比較 seam、field5c、field60 の順に短絡評価し、
    /// 全て一致なら 1、そうでなければ 0 を返す。
    pub fn compare(&self, other: &DataCmp, base: &mut dyn FnMut(&DataCmp) -> bool) -> u8 {
        if base(other) && self.field5c == other.field5c && self.field60 == other.field60 {
            return 1;
        }
        0
    }
}

/// 放射体の状態（0x00ab7810）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Emitter {
    pub accepted: i32,
    pub elapsed: f32,
}

impl Emitter {
    /// 0x00ab7810: 基底 seam を呼び、受理済みか判定 seam が真なら、
    /// 時刻へ経過を加えて保持し、その時刻で更新 seam を呼んだ後に時刻を戻す。
    /// 判定 seam は受理済み（accepted > 0）のとき短絡で呼ばれない。
    pub fn update(
        &mut self,
        time: &mut f32,
        data: u32,
        base: &mut dyn FnMut(),
        check: &mut dyn FnMut() -> bool,
        update: &mut dyn FnMut(&f32, u32),
    ) {
        base();
        if self.accepted > 0 || check() {
            let total = *time + self.elapsed;
            self.elapsed = total;
            let saved = *time;
            *time = total;
            update(time, data);
            *time = saved;
        }
    }
}

/// 自己登録オブジェクト（0x00aa5c40）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct SelfReg {
    pub word00: u32,
    pub byte04: u8,
}

impl SelfReg {
    /// 0x00aa5c40: 基底 seam を呼び、byte04 へ引数を書き、word00 へ
    /// 0xe89930 を書き、大域へ自分の識別子を登録し、その識別子を返す。
    pub fn self_register(
        &mut self,
        param: u8,
        self_id: u32,
        global: &mut u32,
        base: &mut dyn FnMut(),
    ) -> u32 {
        base();
        self.byte04 = param;
        self.word00 = 0xe89930;
        *global = self_id;
        self_id
    }
}

/// バイト比較の対象（0x00aa9880）。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct ByteCmp {
    pub ad: u8,
    pub ae: u8,
    pub af: u8,
}

impl ByteCmp {
    /// 0x00aa9880: 基底比較 seam が真なら、ae、af、ad の順に短絡比較し、
    /// 全一致なら 1、そうでなければ基底結果をそのまま返す。
    pub fn compare_bytes(&self, other: &ByteCmp, base: &mut dyn FnMut(&ByteCmp) -> bool) -> u8 {
        let mut result = base(other);
        if result {
            result = (self.ae == other.ae) && (self.af == other.af) && (self.ad == other.ad);
        }
        result as u8
    }
}

/// 0x00aaac90: 要素破棄 seam を呼び、フラグ bit0 があれば解放 seam を呼び、
/// 自分の識別子を返す。
pub fn buffer_deleting(
    self_id: u32,
    flags: u8,
    destroy_elements: &mut dyn FnMut(),
    free_self: &mut dyn FnMut(),
) -> u32 {
    destroy_elements();
    if flags & 1 != 0 {
        free_self();
    }
    self_id
}

/// 0x00ab9c70: 基底 seam が真で、両方の名前があり、大文字小文字を無視して
/// 一致する場合だけ真を返す。
pub fn name_eq(
    name: Option<&str>,
    other_name: Option<&str>,
    base: &mut dyn FnMut() -> bool,
) -> bool {
    if base() {
        if let (Some(a), Some(b)) = (name, other_name) {
            return a.eq_ignore_ascii_case(b);
        }
    }
    false
}

/// 配列を持つ生成元（0x00aba3c0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct ArraySrc {
    pub values: Vec<i32>,
}

/// 文脈つき生成の結果（0x00aba3c0）。
#[derive(Clone, Debug, Default, PartialEq)]
pub struct CreatedObj {
    pub values: Vec<i32>,
}

impl ArraySrc {
    /// 0x00aba3c0: 生成 seam で結果を作り、初期化 seam へ文脈とともに渡し、
    /// 自分の配列を結果へコピーして返す。
    pub fn create_with_context(
        &self,
        context: i32,
        create: &mut dyn FnMut(i32) -> CreatedObj,
        init: &mut dyn FnMut(&mut CreatedObj, i32),
    ) -> CreatedObj {
        let mut result = create(context);
        init(&mut result, context);
        result.values = self.values.clone();
        result
    }
}
