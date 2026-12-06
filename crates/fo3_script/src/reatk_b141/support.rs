//! 引数抽出 seam の共通型。
//!
//! 原典の引数抽出関数（アドレス 00517950）は UNBLOCK-SPEC の契約どおり
//! 「成功時のみ出力変数を書く・失敗時は即 false」を担う。本下書きでは
//! その呼び出しを `ParseFn` クロージャ seam として受け取り、各コマンドは
//! 原典のローカル変数初期化を再現した `ParamBag` を渡す。

/// 抽出先バッグ。原典の出力ポインタ群に対応する。
#[derive(Clone, Debug)]
pub struct ParamBag {
    /// float 出力（最大5個）
    pub f: [f32; 5],
    /// int 出力（最大4個）
    pub i: [i32; 4],
    /// unsigned 出力（最大4個）
    pub u: [u32; 4],
    /// 1バイト文字出力
    pub byte: u8,
    /// 文字列出力バッファ（原典の 512 バイト級バッファ）
    pub text: [u8; 512],
    /// フォーム／参照出力（0 = なし、識別子は呼び出し側の状態が解釈する）
    pub form: u32,
}

impl Default for ParamBag {
    fn default() -> Self {
        ParamBag { f: [0.0; 5], i: [0; 4], u: [0; 4], byte: 0, text: [0u8; 512], form: 0 }
    }
}

impl ParamBag {
    /// NUL 終端までの文字列として読む。
    pub fn text_string(&self) -> String {
        let end = self.text.iter().position(|&c| c == 0).unwrap_or(self.text.len());
        String::from_utf8_lossy(&self.text[..end]).into_owned()
    }
}

/// 引数抽出 seam。原典どおり、失敗したら false を返し呼び出し側は即座に伝播する。
pub type ParseFn<'a> = dyn FnMut(&mut ParamBag) -> bool + 'a;
