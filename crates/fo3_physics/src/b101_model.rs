//! B101 共通モデル: Havok 配列 (hkArray 相当) と Vec4 の名前つきフィールドモデル。
//! 容量フラグの下位 30 ビットが容量、上位ビットは所有フラグという原典の表現を保つ。
//! 下書き最大化モード: 検証は後段フェーズ。本モジュールは PASS を自己認証しない。

/// 4 成分ベクトル (x, y, z, w)。
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct V4 {
    pub x: f32,
    pub y: f32,
    pub z: f32,
    pub w: f32,
}

impl V4 {
    /// 新規ベクトルを作る。
    pub fn new(x: f32, y: f32, z: f32, w: f32) -> Self {
        Self { x, y, z, w }
    }
}

/// 容量フラグ付き配列モデル。data の長さが size を表す。
#[derive(Clone, Debug)]
pub struct HkArr<T> {
    pub data: Vec<T>,
    pub capacity_and_flags: u32,
}

impl<T> Default for HkArr<T> {
    fn default() -> Self {
        Self { data: Vec::new(), capacity_and_flags: 0x8000_0000 }
    }
}

impl<T> HkArr<T> {
    /// 要素数。
    pub fn size(&self) -> i32 {
        self.data.len() as i32
    }
    /// フラグを除いた容量。
    pub fn capacity(&self) -> i32 {
        (self.capacity_and_flags & 0x3fff_ffff) as i32
    }
    /// 容量だけを差し替える (上位フラグ保持)。
    pub fn set_capacity(&mut self, cap: i32) {
        self.capacity_and_flags =
            (self.capacity_and_flags & 0xc000_0000) | ((cap as u32) & 0x3fff_ffff);
    }
    /// 容量確保シーム (要素サイズはモデルでは不使用、呼び出し順序の保存が目的)。
    pub fn reserve_to(&mut self, new_cap: i32) {
        if new_cap > self.capacity() {
            self.set_capacity(new_cap);
            if (self.data.capacity() as i32) < new_cap {
                self.data.reserve((new_cap as usize) - self.data.len());
            }
        }
    }
    /// 追加用に容量を伸ばす共通手順: 容量不足なら 2 倍 (必要数未満なら必要数)。
    pub fn grow_for(&mut self, needed: i32) {
        if self.capacity() < needed {
            let doubled = self.capacity() * 2;
            let new_cap = if needed >= doubled { needed } else { doubled };
            self.reserve_to(new_cap);
        }
    }
    /// 末尾へ追加する (容量処理は呼び出し側トレースに従う)。
    pub fn push(&mut self, v: T) {
        self.data.push(v);
    }
    /// size を直接設定する (切り詰めのみモデル化、拡張時は埋め値が必要なため呼び出し側で行う)。
    pub fn truncate_to(&mut self, n: i32) {
        if n >= 0 && (n as usize) < self.data.len() {
            self.data.truncate(n as usize);
        }
    }
}

/// 文字列比較シーム相当: バイト列として等しいか (原典の strcmp 系は 0 が一致)。
pub fn str_eq(a: &str, b: &str) -> bool {
    a == b
}

/// 文字列長 (バイト数)。
pub fn str_len(s: &str) -> i32 {
    s.len() as i32
}
