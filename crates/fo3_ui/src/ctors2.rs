//! コンストラクタ群（続き）とシングルトン生成系。

/// VA 0063af70 の状態とグローバル。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Menu63afFields {
    pub fe4: i32,
    pub f70: i32,
    pub f74: i32,
    pub f75: i32,
    pub f7c: i32,
    pub f78: i32,
    pub f80: i32,
}

/// VA 0063af70: グローバルを 0 にしてからフィールドを初期化する。
pub fn ctor_af70(global: &mut usize) -> Menu63afFields {
    *global = 0;
    Menu63afFields {
        fe4: 0,
        f70: 0,
        f74: 0,
        f75: 0,
        f7c: 0,
        f78: 0,
        f80: 3,
    }
}

/// VA 0063bfb0 の状態。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Owner33Fields {
    pub table: usize,
    pub value28: i32,
    pub value30: i32,
    pub value34: i32,
    pub value38: i32,
    pub value3c: i32,
    pub value40: i32,
    pub value44: i32,
    pub value48: i32,
    pub vector: usize,
}

/// VA 0063bfb0: 参照リセットシームを途中で呼び、グローバル真値を立てる。
/// table / vector_const は定数シーム、global_flag はグローバルシーム。
pub fn ctor_bfb0<R: FnMut()>(
    table: usize,
    vector_const: usize,
    reset: &mut R,
    global_flag: &mut bool,
) -> Owner33Fields {
    let mut f = Owner33Fields::default();
    f.table = table;
    f.value28 = 0;
    f.value30 = 0;
    f.value34 = 0;
    f.value38 = 0;
    reset();
    f.value3c = 1;
    f.value40 = 1;
    f.value44 = 0;
    f.value48 = 0;
    f.vector = vector_const;
    *global_flag = true;
    f
}

/// VA 006295a0: 遅延生成シングルトン。無ければ生成シームで作る。
pub fn singleton_95a0<T>(slot: &mut Option<T>, create: impl FnOnce() -> T) -> &mut T {
    if slot.is_none() {
        *slot = Some(create());
    }
    slot.as_mut().unwrap()
}

/// VA 00629bf0: シングルトンがあれば破棄シームを呼んで空にする。
pub fn singleton_destroy<T, D: FnMut(T)>(slot: &mut Option<T>, destroy: &mut D) {
    if let Some(v) = slot.take() {
        destroy(v);
    }
}

/// VA 006301b0: create が真で未生成なら生成し、生成時に登録シーム (0x3c) を呼ぶ。
pub fn singleton_01b0<'a, T>(
    slot: &'a mut Option<T>,
    create_flag: i8,
    create: impl FnOnce() -> T,
    on_create: &mut dyn FnMut(i32),
) -> Option<&'a mut T> {
    if create_flag != 0 && slot.is_none() {
        *slot = Some(create());
        on_create(0x3c);
    }
    slot.as_mut()
}

/// VA 00637e80: 遅延生成シングルトン（リスト）。
pub fn singleton_7e80<T>(slot: &mut Option<T>, create: impl FnOnce() -> T) -> &mut T {
    if slot.is_none() {
        *slot = Some(create());
    }
    slot.as_mut().unwrap()
}
