//! GECK スクリプト字句解析モジュール (Lexer)。

use std::iter::Peekable;
use std::str::Chars;

#[derive(Debug, Clone, PartialEq)]
pub enum Token {
    Keyword(String),
    Identifier(String),
    Number(f32),
    StringLiteral(String),
    Operator(String),
    LParen,
    RParen,
    Comma,
    Dot,
    Newline,
    EOF,
}

pub struct Lexer<'a> {
    input: Peekable<Chars<'a>>,
    /// 直前トークンが値 (識別子・数値・文字列・閉じ括弧) だったか。
    /// `MQ07.90Follow` の `.` を小数点ではなくメンバーアクセスとして
    /// 読むために使う (値の直後の `.` は常に Dot)。
    prev_was_value: bool,
}

impl<'a> Lexer<'a> {
    pub fn new(input: &'a str) -> Self {
        Self {
            input: input.chars().peekable(),
            prev_was_value: false,
        }
    }

    /// 空白とコメントを読み飛ばす。何か消費したら true を返す
    /// (トークン直前の空白有無は `.` の解釈に使う)。
    fn skip_whitespace_and_comments(&mut self) -> bool {
        let mut consumed = false;
        while let Some(&c) = self.input.peek() {
            // 制御文字 (0x7F 等) も空白として読み飛ばす: 出荷データの
            // INFO 終了スクリプトには行頭に 0x7F バイトを含むものが
            // 実在する (INFO 0x000331A2 / 0x0002E719)。旧実装はこれを
            // Operator トークン化し、スクリプト全体がパースエラーで
            // 死んでいた (TEXTPATH-CENSUS-REPORT 参照)。
            if (c.is_whitespace() || (c.is_control() && c != '\n' && c != '\r'))
                && c != '\n'
                && c != '\r'
            {
                consumed = true;
                self.input.next();
            } else if c == ';' {
                consumed = true;
                while let Some(&ch) = self.input.peek() {
                    if ch == '\n' {
                        break;
                    }
                    self.input.next();
                }
            } else {
                break;
            }
        }
        consumed
    }

    pub fn next_token(&mut self) -> Token {
        let tok = self.next_token_inner();
        self.prev_was_value = matches!(
            tok,
            Token::Identifier(_) | Token::Number(_) | Token::StringLiteral(_) | Token::RParen
        );
        tok
    }

    fn next_token_inner(&mut self) -> Token {
        let had_space = self.skip_whitespace_and_comments();
        if let Some(&c) = self.input.peek() {
            if c == '\n' || c == '\r' {
                self.input.next();
                if c == '\r' {
                    if let Some(&'\n') = self.input.peek() {
                        self.input.next();
                    }
                }
                return Token::Newline;
            }
            if c.is_alphabetic() || c == '_' {
                return self.read_identifier_or_keyword();
            } else if c.is_ascii_digit() || c == '-' || c == '.' {
                // 値に密着した '.' はメンバーアクセスの Dot で確定する
                // (`MQ07.90Follow` の `.90` を小数に化かさない)。
                // 空白の後の '.' は小数リテラルの始まりでありうる
                // (実例: `player.setscale .4`) ため、密着した場合のみ。
                if c == '.' && self.prev_was_value && !had_space {
                    self.input.next();
                    return Token::Dot;
                }
                // Could be number or dot
                if c == '.' {
                    let mut temp = self.input.clone();
                    temp.next();
                    if let Some(&next_c) = temp.peek() {
                        if !next_c.is_ascii_digit() {
                            self.input.next();
                            return Token::Dot;
                        }
                    }
                }
                return self.read_number();
            } else if c == '"' {
                return self.read_string();
            } else {
                return self.read_operator_or_punct();
            }
        }
        Token::EOF
    }

    fn read_identifier_or_keyword(&mut self) -> Token {
        let mut s = String::new();
        while let Some(&c) = self.input.peek() {
            if c.is_alphanumeric() || c == '_' {
                s.push(c);
                self.input.next();
            } else {
                break;
            }
        }
        let lower = s.to_ascii_lowercase();
        match lower.as_str() {
            "begin" | "end" | "if" | "else" | "elseif" | "endif" | "set" | "to" | "return"
            | "activate" => Token::Keyword(lower),
            _ => Token::Identifier(s),
        }
    }

    fn read_number(&mut self) -> Token {
        let mut s = String::new();
        if let Some(&'-') = self.input.peek() {
            s.push('-');
            self.input.next();
        }

        // Handle hex: 0x or 0X
        if let Some(&'0') = self.input.peek() {
            s.push('0');
            self.input.next();
            if let Some(&'x') | Some(&'X') = self.input.peek() {
                s.push('x');
                self.input.next();
                while let Some(&c) = self.input.peek() {
                    if c.is_ascii_hexdigit() {
                        s.push(c);
                        self.input.next();
                    } else {
                        break;
                    }
                }
                // We parse hex into f32 for now, or just return an Identifier since we don't have Hex Token
                // But typically hex forms are FormIDs. In Expr we can parse f32 from hex.
                if let Ok(num) = u32::from_str_radix(&s[2..], 16) {
                    return Token::Number(num as f32);
                } else {
                    return Token::Identifier(s);
                }
            }
        }

        while let Some(&c) = self.input.peek() {
            if c.is_ascii_digit() || c == '.' {
                s.push(c);
                self.input.next();
            } else {
                break;
            }
        }
        // 数字で始まる変数名: 出荷データには `MQ07.90Follow` のように
        // 数字始まりの SLSD 変数名が実在する (INFO 0x0003174E 等 6 件)。
        // 数字の直後に英字/_ が続けば、続きも含めた全体で判定する:
        // 全体が 16 進数字のみで 8 文字以内なら FormID リテラル
        // (`0000000F` = キャップ等、実スクリプトの通常形) として数値、
        // それ以外は識別子 (`90Follow`) とする。旧実装は Number(90) +
        // Identifier(Follow) に割れ、`set` の対象パースが失敗して
        // スクリプト全体が死んでいた。
        if s.chars().next().is_some_and(|c| c.is_ascii_digit()) {
            if let Some(&c) = self.input.peek() {
                if c.is_alphabetic() || c == '_' {
                    while let Some(&c) = self.input.peek() {
                        if c.is_alphanumeric() || c == '_' {
                            s.push(c);
                            self.input.next();
                        } else {
                            break;
                        }
                    }
                    if s.len() <= 8 && s.chars().all(|c| c.is_ascii_hexdigit()) {
                        if let Ok(num) = u32::from_str_radix(&s, 16) {
                            return Token::Number(num as f32);
                        }
                    }
                    return Token::Identifier(s);
                }
            }
        }
        if s == "-" || s == "." {
            return Token::Operator(s);
        }
        if let Ok(num) = s.parse::<f32>() {
            Token::Number(num)
        } else {
            Token::Identifier(s)
        }
    }
    fn read_string(&mut self) -> Token {
        self.input.next(); // skip "
        let mut s = String::new();
        while let Some(&c) = self.input.peek() {
            if c == '"' {
                self.input.next();
                break;
            }
            s.push(c);
            self.input.next();
        }
        Token::StringLiteral(s)
    }

    fn read_operator_or_punct(&mut self) -> Token {
        let c = self.input.next().unwrap();
        match c {
            '(' => Token::LParen,
            ')' => Token::RParen,
            ',' => Token::Comma,
            '.' => Token::Dot,
            '=' | '!' | '<' | '>' | '&' | '|' | '+' | '-' | '*' | '/' => {
                let mut op = c.to_string();
                if let Some(&next_c) = self.input.peek() {
                    if (c == '=' && next_c == '=')
                        || (c == '!' && next_c == '=')
                        || (c == '<' && next_c == '=')
                        || (c == '>' && next_c == '=')
                        || (c == '&' && next_c == '&')
                        || (c == '|' && next_c == '|')
                    {
                        op.push(next_c);
                        self.input.next();
                    }
                }
                Token::Operator(op)
            }
            _ => Token::Operator(c.to_string()),
        }
    }
}
