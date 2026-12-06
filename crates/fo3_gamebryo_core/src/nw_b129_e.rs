//! B129 下書き (e): 設定オブジェクト所有者・遅延生成・連鎖破棄のモデル。
//!
//! 設定オブジェクト (原典のグローバル保持者) への委譲行を集めた。
//! 保持者の有無・遅延・旗の分岐は保持し、実処理はシームへ分離する。

/// ポインタの代替トークン (0 = 無効)。
pub type Token = usize;

/// 設定保持者のモデル。
#[derive(Default)]
pub struct SettingsHolder {
    /// 汎用フラグ (原典 +0x0C 相当)。
    pub flag0c: bool,
    /// 遅延フラグ。
    pub deferred: bool,
    /// 単一フラグ。
    pub flag: bool,
    /// 無効フラグ (生成行用)。
    pub disabled: bool,
    /// 対象オブジェクト。
    pub target: Token,
    /// 対象オブジェクト 2。
    pub target2: Token,
    /// 蓄積合計。
    pub total: i32,
    /// 保持値。
    pub value: i32,
}

/// 設定保持者への委譲群。
impl SettingsHolder {
    /// 原典 0x006cd980: 保持要素があれば破棄シームへ渡す。
    pub fn dispose_held(held: &mut Token, dispose: &mut dyn FnMut(Token)) {
        if *held != 0 {
            let t = *held;
            dispose(t);
            *held = 0;
        }
    }

    /// 原典 0x006cd9a0: フラグが立てば true、他は対象の検査シーム結果。
    pub fn query_flag(&self, target: Token, test: &dyn Fn(Token, i32, i32) -> bool) -> bool {
        if self.flag0c {
            return true;
        }
        test(target, 0, 0)
    }

    /// 原典 0x006cd9c0: フラグが立てば保持値を、他はノードの値
    /// (-1 なら代替フィールド) を返す。
    pub fn query_value(&self, held_value: i32, node_value: i32, node_fallback: i32) -> i32 {
        if self.flag0c {
            return held_value;
        }
        if node_value != -1 { node_value } else { node_fallback }
    }

    /// 原典 0x006cd9f0: 遅延時は保持値へ書き、他は対象へ設定シームを呼ぶ。
    pub fn set_value(&mut self, new_value: i32, mode: u32, set: &mut dyn FnMut(Token, i32, u32)) {
        if self.deferred {
            self.value = new_value;
        } else {
            set(self.target, new_value, mode);
        }
    }

    /// 原典 0x006cda30: フラグ時は合計へ加算し、他は装置更新シームを呼ぶ。
    pub fn add_value(&mut self, n: i32, mode: u32, update: &mut dyn FnMut(Token, i32, u32)) {
        if self.flag {
            self.total += n;
        } else {
            update(self.target, n, mode);
        }
    }

    /// 原典 0x006cddc0: 保持者の取得シームへ保持値を渡して返す。
    pub fn get_via_holder(&self, val00: &str, get: &dyn Fn(&str) -> Token) -> Token {
        get(val00)
    }

    /// 原典 0x006cddd0: 保持者の適用シームへ値を渡す。
    pub fn apply_via_holder(&self, value: Token, apply: &mut dyn FnMut(Token)) {
        apply(value);
    }

    /// 原典 0x006cdde0: 準備済みなら true。未準備なら初期化シームを
    /// 呼んでから準備状態を読み直す。
    pub fn ensure_ready(ready: &mut bool, init: &mut dyn FnMut(&mut bool)) -> bool {
        if *ready {
            return true;
        }
        init(ready);
        *ready
    }

    /// 原典 0x006cde00: 対象の呼び出しシームへデータとサイズを渡す。
    pub fn invoke_target(target: Token, bytes: &[u8], invoke: &mut dyn FnMut(Token, &[u8])) {
        invoke(target, bytes);
    }

    /// 原典 0x006cdbd0: 保持者の登録シームへ (id, value, 0, 0) を渡す。
    pub fn register_self(&self, id: Token, value: Token, register: &mut dyn FnMut(Token, Token, i32, i32)) {
        register(id, value, 0, 0);
    }

    /// 原典 0x006cdbf0: 保持者へ (対象, データ) を渡し、続けて自分を渡す。
    pub fn submit_self(
        &self,
        object: Token,
        bytes: Token,
        self_token: Token,
        submit: &mut dyn FnMut(Token, Token),
        attach: &mut dyn FnMut(Token),
    ) {
        submit(object, bytes);
        attach(self_token);
    }
}

/// 原典 0x006cd8e0: 設定ストリーム所有者の構築。
/// 無効でなければ生成シームでストリームを作る。
pub struct StreamOwner {
    /// ストリームトークン。
    pub stream: Token,
    /// 補助フィールド 1。
    pub field108: i32,
    /// 補助フィールド 2。
    pub field10c: i32,
    /// 状態。
    pub state: i32,
}

impl StreamOwner {
    /// 全フィールドを 0 にし、無効でなければストリームを生成する。
    pub fn new(path: &str, flag: u8, value: i32, disabled: bool, make: &dyn Fn(&str, bool, i32, i32) -> Token) -> Self {
        let mut me = Self { stream: 0, field108: 0, field10c: 0, state: 0 };
        if !disabled {
            me.stream = make(path, flag != 0, value, 0);
        }
        me
    }
}

/// 原典 0x006ce1d0: 変換器の構築。二つの対応表を初期化し、件数を 0 に
/// してから登録シームを 0 で呼ぶ。
pub struct Converter {
    /// 件数。
    pub count: u32,
}

impl Converter {
    /// 対応表初期化はシーム (大きさを受ける)。
    pub fn new(hash_size: u32, init_maps: &mut dyn FnMut(u32), register: &mut dyn FnMut(i32)) -> Self {
        init_maps(hash_size);
        let me = Self { count: 0 };
        register(0);
        me
    }
}

/// 原典 0x006c0ec0: 内側要素が空の時だけ生成シームで補う。
pub fn ensure_inner_object(
    inner_present: bool,
    inner_slot: &mut Token,
    inner_key: Token,
    alloc: &dyn Fn(i32, i32) -> Token,
    make: &dyn Fn(Token, Token, Token) -> Token,
) {
    if inner_present && *inner_slot == 0 {
        *inner_slot = make(inner_key, inner_key, alloc(7, 0));
    }
}

/// 連鎖ノード (原典 0x006c0f70 の再帰的連鎖破棄用)。
pub struct ChainNode {
    /// 先頭値。
    pub head_value: f32,
    /// 次ノード。
    pub next: Option<Box<ChainNode>>,
}

impl ChainNode {
    /// 原典 0x006c0f70: 連鎖を辿り、各ノードを切り離して再帰処理し、
    /// 解放シームへ渡す。最後に先頭値を 0.0 にする。
    pub fn teardown(&mut self, free: &mut dyn FnMut()) {
        if self.next.is_some() {
            loop {
                let mut node = match self.next.take() {
                    Some(n) => n,
                    None => break,
                };
                let following = node.next.take();
                node.teardown(free);
                free();
                self.next = following;
                if self.next.is_none() {
                    break;
                }
            }
        }
        self.head_value = 0.0;
    }
}

/// 原典 0x006c6550: 所有者の構築。フィールドを 0 にし初期化シームを呼ぶ。
pub struct PairOwner {
    /// 補助フィールド。
    pub field08: i32,
}

impl PairOwner {
    /// 初期化シームへは (第一, 第二, 自分トークン, 第三) を渡す。
    pub fn new(first: Token, second: Token, third: i32, self_token: Token, init: &mut dyn FnMut(Token, Token, Token, i32)) -> Self {
        let me = Self { field08: 0 };
        init(first, second, self_token, third);
        me
    }
}

/// 原典 0x006cdfb0: 保持表に在ればキーをそのまま返し、無ければ
/// 対応表シームの結果 (無ければ 0) を返す。
pub fn resolve_key(
    key: Token,
    in_reserved: &dyn Fn(Token) -> bool,
    map_lookup: &dyn Fn(Token, &mut Token) -> bool,
) -> Token {
    if in_reserved(key) {
        return key;
    }
    let mut result: Token = 0;
    if map_lookup(key, &mut result) {
        result
    } else {
        0
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn holder_branches() {
        let mut h = SettingsHolder { flag0c: true, ..Default::default() };
        assert_eq!(h.query_value(11, 22, 33), 11);
        h.flag0c = false;
        assert_eq!(h.query_value(11, -1, 33), 33);
        assert_eq!(h.query_value(11, 22, 33), 22);
        h.deferred = true;
        let mut calls = 0;
        h.set_value(5, 0, &mut |_, _, _| calls += 1);
        assert_eq!(h.value, 5);
        assert_eq!(calls, 0);
    }

    #[test]
    fn stream_owner_disabled() {
        let make = |_: &str, _: bool, _: i32, _: i32| 99usize;
        let o = StreamOwner::new("p", 1, 3, true, &make);
        assert_eq!(o.stream, 0);
        let o2 = StreamOwner::new("p", 1, 3, false, &make);
        assert_eq!(o2.stream, 99);
    }

    #[test]
    fn chain_teardown_frees_each() {
        let mut head = ChainNode {
            head_value: 1.5,
            next: Some(Box::new(ChainNode {
                head_value: 2.5,
                next: Some(Box::new(ChainNode { head_value: 3.5, next: None })),
            })),
        };
        let mut freed = 0;
        head.teardown(&mut || freed += 1);
        assert_eq!(freed, 2);
        assert_eq!(head.head_value, 0.0);
        assert!(head.next.is_none());
    }

    #[test]
    fn resolve_key_paths() {
        let in_res = |k: Token| k == 7;
        let lookup = |_: Token, out: &mut Token| { *out = 55; true };
        assert_eq!(resolve_key(7, &in_res, &lookup), 7);
        assert_eq!(resolve_key(8, &in_res, &lookup), 55);
        let miss = |_: Token, _: &mut Token| false;
        assert_eq!(resolve_key(8, &in_res, &miss), 0);
    }
}
