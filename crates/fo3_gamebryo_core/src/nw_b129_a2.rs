//! B129 下書き (a2): 名前つきハンドル・表引き・復号表のモデル。

/// ポインタの代替トークン (0 = 無効)。
pub use crate::nw_b129_a::Token;

/// 原典 0x006c0b30: 名前から開く所有者の構築。
/// パス整形・オープン・破棄はシーム。
pub struct NamedHandle {
    /// カウンタ (構築時に 0)。
    pub counter: i32,
    /// ハンドルの有効性 (無い場合は None)。
    pub handle_valid: Option<bool>,
}

impl NamedHandle {
    /// パスを整形し、開き、無効なら破棄して空にする。
    pub fn new(
        name: &str,
        format_path: &dyn Fn(&str) -> String,
        open: &dyn Fn(&str) -> Option<bool>,
        dispose: &mut dyn FnMut(),
    ) -> Self {
        let mut me = Self { counter: 0, handle_valid: None };
        let path = format_path(name);
        let handle = open(&path);
        match handle {
            Some(true) => me.handle_valid = Some(true),
            Some(false) => {
                dispose();
                me.handle_valid = None;
            }
            None => me.handle_valid = None,
        }
        me
    }
}

/// 原典 0x006c0f50: 比較シームを呼び、常に true を返す。
pub fn compare_always_true(a: Token, b: Token, global_token: Token, cmp: &dyn Fn(Token, Token, Token)) -> bool {
    cmp(a, b, global_token);
    true
}

/// 原典 0x006c1530: 引数が空なら確保シームで補ってから本体シームへ渡す。
pub fn ensure_arg_then_impl(
    owner: Token,
    arg: Token,
    alloc: &dyn Fn(i32, i32) -> Token,
    body: &dyn Fn(Token, Token) -> bool,
) -> bool {
    let mut a = arg;
    if a == 0 {
        a = alloc(7, 0);
    }
    body(owner, a)
}

/// 原典 0x006c4450: 一次表が 0 の要素だけ二次表で補う。
pub fn table_fallback(primary: &[i32], secondary: &[u32], index: usize) -> i32 {
    let mut result = primary[index];
    if result == 0 {
        result = secondary[index] as i32;
    }
    result
}

/// 原典 0x006c4e80: 素材番号から表を引く。範囲外は 0。
pub fn material_index(table: &[i32; 32], material: i32) -> i32 {
    if (material.wrapping_sub(1) as u32) <= 30 {
        return table[material as usize];
    }
    0
}

/// 原典 0x006c4ea0: 保持値を 0 に戻してから再計算シームを返す。
pub fn reset_and_recompute(stored: &mut i32, recompute: &dyn Fn() -> i32) -> i32 {
    *stored = 0;
    recompute()
}

/// 原典 0x006c4eb0: TLS フィールドを読み、そのまま書き戻す (観測上は不変)。
pub fn tls_touch(field: &mut i32) {
    let old = *field;
    *field = old;
}

/// 原典 0x006d32e0: 表要素の値に 1 を足して返す。
pub fn table_value_plus_one(table: &[u32], index: usize) -> u32 {
    table[index] + 1
}

/// 原典 0x006d6d90: 下位 6 ビットでスロット表を引く。
pub fn slot_table_at(table: &[Token; 64], index: usize) -> Token {
    table[index & 0x3F]
}

/// 原典 0x006d6d50: 復号表の構築。先頭 103 バイトを 255 で埋め、
/// 置換表の位置へ順番号を書き、件数を 42 にする。
pub fn build_decode_table(table: &mut [u8; 256], perm: &[u8; 42], count_out: &mut u32) {
    for slot in table.iter_mut().take(103) {
        *slot = 255;
    }
    *count_out = 42;
    for (i, &p) in perm.iter().enumerate() {
        table[p as usize] = i as u8;
    }
}


#[cfg(test)]
mod tests {
    use crate::nw_b129_a::*;
    use crate::nw_b129_a2::*;

    struct FakeSeek { open: bool, calls: Vec<(u32, u32)> }
    impl SeekStream for FakeSeek {
        fn is_open(&self) -> bool { self.open }
        fn seek_to(&mut self, pos: u32, mode: u32) { self.calls.push((pos, mode)); }
    }

    #[test]
    fn seek_rejects_and_accepts() {
        let mut fake = FakeSeek { open: true, calls: Vec::new() };
        let mut f = SeekFile { size: 100, position: 0, stream: Some(&mut fake) };
        assert_eq!(f.seek(-1, 7), 1);
        assert_eq!(f.seek(101, 7), 1);
        assert_eq!(f.seek(50, 7), 0);
        assert_eq!(f.position, 50);
        drop(f);
        // 呼び出しは成功時の 1 回だけ
        let mut fake2 = FakeSeek { open: false, calls: Vec::new() };
        let mut f2 = SeekFile { size: 100, position: 0, stream: Some(&mut fake2) };
        assert_eq!(f2.seek(10, 7), 1);
    }

    #[test]
    fn adjust_stores_and_returns_input() {
        let mut store = 0;
        assert_eq!(adjust_and_store(10, 100, 4, &mut store), 10);
        assert_eq!(store, 2);
        assert_eq!(adjust_and_store(-10, 100, 4, &mut store), -10);
        assert_eq!(store, 22);
    }

    #[test]
    fn radio_flags() {
        let mut g = RadioGlobals { flags: 0b101, shutdown: false, mode: 0, field44: 0, state_present: false, stored_enabled: false };
        g.mark_flag_a();
        assert_eq!(g.flags, 0b110);
    }

    #[test]
    fn volume_clamps() {
        let pow = |v: f32, e: f32| v.powf(e);
        assert_eq!(radio_volume(None, &pow, false, 1.0), 0.0);
        let st = RadioState { level: 100 };
        assert!((radio_volume(Some(&st), &pow, false, 1.0) - 1.0).abs() < 1e-6);
        let st2 = RadioState { level: 25 };
        let v = radio_volume(Some(&st2), &pow, true, 0.5);
        assert!((v - 0.5 * 0.25f32.powf(0.75)).abs() < 1e-6);
    }

    #[test]
    fn find_key_stops_at_sentinel() {
        let nodes = [
            KeyNode { has_next: true, item: Some((3, 30)) },
            KeyNode { has_next: true, item: Some((5, 50)) },
            KeyNode { has_next: false, item: None },
        ];
        assert_eq!(find_by_key(&nodes, 5), 50);
        assert_eq!(find_by_key(&nodes, 9), 0);
        assert_eq!(find_by_key(&nodes, 3), 30);
    }

    #[test]
    fn material_range() {
        let mut t = [0i32; 32];
        t[1] = 11; t[31] = 31;
        assert_eq!(material_index(&t, 1), 11);
        assert_eq!(material_index(&t, 31), 31);
        assert_eq!(material_index(&t, 0), 0);
        assert_eq!(material_index(&t, 32), 0);
    }

    #[test]
    fn decode_table_build() {
        let mut table = [0u8; 256];
        let mut perm = [0u8; 42];
        for (i, p) in perm.iter_mut().enumerate() { *p = (i * 3) as u8; }
        let mut count = 0;
        build_decode_table(&mut table, &perm, &mut count);
        assert_eq!(count, 42);
        assert_eq!(table[0], 0);
        assert_eq!(table[3], 1);
        assert_eq!(table[200], 0);
        assert_eq!(table[100], 255);
    }
}
