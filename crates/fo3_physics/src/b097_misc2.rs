//! 生成・所有者初期化の残り（009f2720 / 009f33f0 / 009eead0 / 009eeb30 / 009f2720 系）。

/// VA 009f2720: フラグ初期化値と検索ヒット時の flag60 差し替え規則。
#[derive(Clone, Copy, Debug)]
pub struct Flags2720 {
    pub f60: bool,
    pub f61: bool,
    pub f62: bool,
    pub f63: bool,
    pub f64: bool,
    pub f65: bool,
    pub value68: f32,
}

/// VA 009f2720 本体（初期化部分）。説明文比較・検索はシーム（hit と hit 値を受け取る）。
pub fn f009f2720(hit: Option<bool>) -> Flags2720 {
    let mut f = Flags2720 {
        f60: true,
        f61: false,
        f62: false,
        f63: true,
        f64: true,
        f65: true,
        value68: -1.0,
    };
    if let Some(v) = hit {
        f.f60 = v;
    }
    f
}

/// VA 009f33f0: 型チェック部分。type 1/2 は無条件 ok、それ以外は索引シームで判定する。
pub fn f009f33f0_ok(type_id: i32, index_of: &dyn Fn(i32) -> i32) -> bool {
    if type_id != 1 && type_id != 2 {
        index_of(type_id) != -1
    } else {
        true
    }
}

/// VA 009f33f0: 対象要素（unk50==6 かつ unk08==0）を末尾と入れ替えて除去する走査（逆順）。
pub fn f009f33f0_filter(items: &mut Vec<(i32, i32)>) -> Vec<(i32, i32)> {
    let mut removed = Vec::new();
    let mut i = items.len() as i32 - 1;
    while i >= 0 {
        let it = items[i as usize];
        if it.0 == 6 && it.1 == 0 {
            removed.push(it);
            let last = items.pop().unwrap();
            if (i as usize) < items.len() {
                items[i as usize] = last;
            }
        }
        i -= 1;
    }
    removed
}

/// VA 009eead0: 確保引数 (0x1c, 0x1a) と初期化フィールド。
pub fn f009eead0_args(c: bool) -> (i32, i32, u8, bool) {
    (0x1c, 0x1a, 1, c)
}

/// VA 009eeb30: 確保と生成の骨格引数（サイズはシーム、整列 26、生成引数 (input, 1)）。
pub fn f009eeb30_args(option: u8) -> (i32, u8, i32) {
    (26, option, 1)
}
