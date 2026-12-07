//! コマンド振り分け。正典根拠: vv-117/canon/0048c7c0.txt。
//! 接頭辞・接尾辞・空名の代替文字列は正典ではグローバル文字列であり、
//! 本移植では環境として引数で渡す。

/// 小さい適用値 (float 1 個 + バイト 5 個)。
#[derive(Clone, Copy, PartialEq, Debug)]
pub struct SmallValue {
    /// 浮動小数値。
    pub f: f32,
    /// バイト列。
    pub a: u8,
    /// バイト列。
    pub b: u8,
    /// バイト列。
    pub c: u8,
    /// バイト列。
    pub d: u8,
    /// バイト列。
    pub e: u8,
}

/// コマンド対象オブジェクトのモデル。
pub struct CommandObject {
    /// フラグ (オフセット 0x30)。
    pub flags: i32,
    /// 名前 (無い場合もある)。
    pub name: Option<String>,
    /// リセット呼び出し回数。
    pub reset_calls: u32,
    /// 適用された SmallValue の記録。
    pub applied: Vec<SmallValue>,
}

impl CommandObject {
    /// リセット。
    pub fn reset(&mut self) {
        self.reset_calls += 1;
    }
    /// SmallValue の適用。
    pub fn apply(&mut self, s: &SmallValue) {
        self.applied.push(*s);
    }
}

/// 大きな読み込みオブジェクトのモデル (生成・初期化・読み込み)。
pub trait BigLoader {
    /// 対象オブジェクトで初期化する。
    fn init(&mut self, obj: &CommandObject);
    /// パスから読み込む。
    fn load(&mut self, path: &str);
}

/// コマンド環境 (正典のグローバル文字列群)。
pub struct CommandEnv {
    /// パス接頭辞。
    pub prefix: String,
    /// 名前が無いときに使う空文字列。
    pub empty: String,
    /// パス接尾辞。
    pub suffix: String,
}

/// 正典 0048c7c0: sel 0 と 1 は無条件に 1。sel 3 のときだけ対象を見て、
/// code 0x70 でフラグ bit0 を立て、0x71 で落とし、0x72 でリセット +
/// ゼロ SmallValue 適用、0x73 は何もしない (戻り値 0 のまま)、
/// 0x7a で大きなオブジェクトを生成し prefix + 名前 + suffix のパスを
/// 読み込む (名前が無ければ空文字列を使う)。それ以外は 0。
/// パスバッファは 0x104 バイトで、文字列はその範囲に収まるよう切る。
pub fn stat_command(
    obj: Option<&mut CommandObject>,
    sel: i32,
    code: i32,
    env: &CommandEnv,
    big: &mut dyn BigLoader,
) -> i32 {
    let mut r = 0;
    match sel {
        0 => {
            r = 1;
        }
        1 => {
            r = 1;
        }
        3 => {
            if let Some(o) = obj {
                let c = code;
                if c == 0x70 {
                    o.flags |= 1;
                    r = 1;
                } else if c == 0x71 {
                    o.flags &= !1;
                    r = 1;
                } else if c == 0x72 {
                    o.reset();
                    let s = SmallValue { f: 0.0, a: 0, b: 0, c: 0, d: 0, e: 0 };
                    o.apply(&s);
                    r = 1;
                } else if c == 0x73 {
                    // 正典どおり何もしない。
                } else if c == 0x7a {
                    big.init(o);
                    let n: &str = match &o.name {
                        Some(name) => name.as_str(),
                        None => env.empty.as_str(),
                    };
                    let mut path = String::new();
                    path.push_str(&env.prefix);
                    path.push_str(n);
                    path.push_str(&env.suffix);
                    // 0x104 バイトバッファ (末尾 NUL 分を除き 0x103 まで)。
                    if path.len() > 0x103 {
                        path.truncate(0x103);
                    }
                    big.load(&path);
                    r = 1;
                }
            }
        }
        _ => {}
    }
    r
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Big {
        inited: bool,
        loaded: Option<String>,
    }
    impl BigLoader for Big {
        fn init(&mut self, _obj: &CommandObject) {
            self.inited = true;
        }
        fn load(&mut self, path: &str) {
            self.loaded = Some(path.to_string());
        }
    }

    fn env() -> CommandEnv {
        CommandEnv { prefix: "pre/".into(), empty: "".into(), suffix: ".ext".into() }
    }

    #[test]
    fn dispatch_table() {
        let mut big = Big { inited: false, loaded: None };
        let mut o = CommandObject { flags: 0, name: Some("abc".into()), reset_calls: 0, applied: vec![] };
        assert_eq!(stat_command(Some(&mut o), 0, 0, &env(), &mut big), 1);
        assert_eq!(stat_command(Some(&mut o), 1, 0, &env(), &mut big), 1);
        assert_eq!(stat_command(Some(&mut o), 2, 0x70, &env(), &mut big), 0);
        assert_eq!(stat_command(Some(&mut o), 3, 0x70, &env(), &mut big), 1);
        assert_eq!(o.flags, 1);
        assert_eq!(stat_command(Some(&mut o), 3, 0x71, &env(), &mut big), 1);
        assert_eq!(o.flags, 0);
        assert_eq!(stat_command(Some(&mut o), 3, 0x73, &env(), &mut big), 0);
        assert_eq!(stat_command(Some(&mut o), 3, 0x72, &env(), &mut big), 1);
        assert_eq!(o.reset_calls, 1);
        assert_eq!(o.applied.len(), 1);
        assert_eq!(stat_command(Some(&mut o), 3, 0x7a, &env(), &mut big), 1);
        assert!(big.inited);
        assert_eq!(big.loaded.as_deref(), Some("pre/abc.ext"));
        // 対象なしの sel 3 は 0
        assert_eq!(stat_command(None, 3, 0x70, &env(), &mut big), 0);
    }
}
