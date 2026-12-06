// Postfix expression evaluator. Canon address in comments: 0x0050db30.
// Tokenizer (canon callee at 0x0050d490) is a seam: caller supplies tokens.

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Value {
    Int(i64),
    Float(f64),
}
impl Value {
    fn as_f64(self) -> f64 {
        match self {
            Value::Int(i) => i as f64,
            Value::Float(f) => f,
        }
    }
    fn truthy(self) -> bool {
        match self {
            Value::Int(i) => i != 0,
            Value::Float(f) => f != 0.0,
        }
    }
}

#[derive(Clone, PartialEq, Debug)]
pub enum Token {
    Operand(String),
    Op(u32), // operator code per canon enum (2..=15)
}

pub const ERR_OUT_OF_MEMORY: u32 = 1;
pub const ERR_DIVIDE_BY_ZERO: u32 = 2;
pub const ERR_STACK_UNDERFLOW: u32 = 3;
pub const ERR_SYNTAX: u32 = 4;

pub struct Evaluator {
    pub error: Option<u32>,
    pub unhandled_log: Vec<String>,
}

fn parse_int(s: &str) -> Option<i64> {
    // canon integer test + strtol-like parse seam
    let t = s.trim();
    if t.is_empty() {
        return None;
    }
    t.parse::<i64>().ok()
}
fn parse_float(s: &str) -> Option<f64> {
    s.trim().parse::<f64>().ok()
}

impl Evaluator {
    pub fn new(error_preset: bool) -> Self {
        Evaluator { error: if error_preset { Some(ERR_SYNTAX) } else { None }, unhandled_log: Vec::new() }
    }
    fn fail(&mut self, e: u32) -> f64 {
        self.error = Some(e);
        0.0
    }
    /// variable lookup seam (canon callee at 0x00517660): returns value or None on failure.
    pub fn evaluate(
        &mut self,
        tokens: &[Token],
        postfix_size: usize,
        endian: bool,
        lookup: &mut dyn FnMut(&str) -> Option<f64>,
    ) -> f64 {
        if postfix_size == 0 || self.error.is_some() {
            return 0.0;
        }
        if postfix_size > 512 {
            self.error = Some(ERR_OUT_OF_MEMORY);
            return 0.0;
        }
        let mut stack: Vec<Value> = Vec::new();
        for tok in tokens {
            match tok {
                Token::Op(op) if *op < 16 && *op > 1 => {
                    let op = *op;
                    let Some(v1) = stack.pop() else { return self.fail(ERR_STACK_UNDERFLOW) };
                    if op == 15 {
                        // unary minus
                        stack.push(match v1 {
                            Value::Int(i) => Value::Int(-i),
                            Value::Float(f) => Value::Float(-f),
                        });
                        continue;
                    }
                    let Some(v2) = stack.pop() else { return self.fail(ERR_STACK_UNDERFLOW) };
                    // v2 = left, v1 = right
                    let out: Value = match op {
                        2 => Value::Int((v2.truthy() && v1.truthy()) as i64),
                        3 => Value::Int((v2.truthy() || v1.truthy()) as i64),
                        4 => Value::Int((cmp_le(v2, v1)) as i64),
                        5 => Value::Int((cmp(v2, v1) == std::cmp::Ordering::Less) as i64),
                        6 => Value::Int((cmp_ge(v2, v1)) as i64),
                        7 => Value::Int((cmp(v2, v1) == std::cmp::Ordering::Greater) as i64),
                        8 => Value::Int((values_equal(v2, v1)) as i64),
                        9 => Value::Int((!values_equal(v2, v1)) as i64),
                        10 => arith(v2, v1, Arith::Sub),
                        11 => arith(v2, v1, Arith::Add),
                        12 => arith(v2, v1, Arith::Mul),
                        13 | 14 => {
                            match divmod(self, v2, v1, op == 13, endian) {
                                Ok(v) => v,
                                Err(e) => return self.fail(e),
                            }
                        }
                        _ => {
                            self.unhandled_log.push(format!("unhandled operator {op}"));
                            Value::Int(0)
                        }
                    };
                    stack.push(out);
                }
                _ => {
                    // operand (also paren/count tokens fall here in canon token stream handling)
                    let text = match tok {
                        Token::Operand(s) => s.clone(),
                        Token::Op(c) => c.to_string(),
                    };
                    let v = if let Some(i) = parse_int(&text) {
                        Value::Int(i)
                    } else if let Some(f) = parse_float(&text) {
                        Value::Float(f)
                    } else {
                        let r = lookup(&text);
                        if endian {
                            Value::Float(r.unwrap_or(0.0))
                        } else {
                            match r {
                                Some(f) => Value::Float(f),
                                None => return self.fail(ERR_SYNTAX),
                            }
                        }
                    };
                    stack.push(v);
                }
            }
        }
        if let Some(v) = stack.pop() {
            if stack.is_empty() {
                return v.as_f64();
            }
            return self.fail(ERR_SYNTAX);
        }
        self.fail(ERR_SYNTAX)
    }
}

fn cmp(a: Value, b: Value) -> std::cmp::Ordering {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x.cmp(&y),
        _ => a.as_f64().partial_cmp(&b.as_f64()).unwrap_or(std::cmp::Ordering::Equal),
    }
}
fn cmp_le(a: Value, b: Value) -> bool {
    matches!(cmp(a, b), std::cmp::Ordering::Less | std::cmp::Ordering::Equal)
}
fn cmp_ge(a: Value, b: Value) -> bool {
    matches!(cmp(a, b), std::cmp::Ordering::Greater | std::cmp::Ordering::Equal)
}
fn values_equal(a: Value, b: Value) -> bool {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => x == y,
        _ => a.as_f64() == b.as_f64(),
    }
}
enum Arith { Add, Sub, Mul }
fn arith(a: Value, b: Value, k: Arith) -> Value {
    match (a, b) {
        (Value::Int(x), Value::Int(y)) => Value::Int(match k {
            Arith::Add => x.wrapping_add(y),
            Arith::Sub => x.wrapping_sub(y),
            Arith::Mul => x.wrapping_mul(y),
        }),
        _ => {
            let (x, y) = (a.as_f64(), b.as_f64());
            Value::Float(match k {
                Arith::Add => x + y,
                Arith::Sub => x - y,
                Arith::Mul => x * y,
            })
        }
    }
}
fn divmod(ev: &mut Evaluator, a: Value, b: Value, is_div: bool, endian: bool) -> Result<Value, u32> {
    let _ = ev;
    // divisor is b (right operand)
    let b_zero = !b.truthy();
    if b_zero && !endian {
        return Err(ERR_DIVIDE_BY_ZERO);
    }
    // endian zero: canon sets divisor double field to 1.0
    let b_eff = if b_zero { Value::Float(1.0) } else { b };
    if b_zero {
        if let (Value::Int(_), Value::Int(_)) = (a, b) {
            // UB-adjacent in canon (see MAPPING); do not reproduce.
            return Ok(Value::Int(0));
        }
    }
    Ok(match (a, b_eff) {
        (Value::Int(x), Value::Int(y)) => {
            if is_div { Value::Int(x / y) } else { Value::Int(x % y) }
        }
        (Value::Int(x), Value::Float(y)) => {
            if is_div { Value::Float(x as f64 / y) } else { Value::Float((x % (y as i64)) as f64) }
        }
        (Value::Float(x), Value::Int(y)) => {
            if is_div { Value::Float(x / y as f64) } else { Value::Float(((x as i64) % y) as f64) }
        }
        (Value::Float(x), Value::Float(y)) => {
            if is_div { Value::Float(x / y) } else { Value::Float(((x as i64) % (y as i64)) as f64) }
        }
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    fn toks(s: &str) -> Vec<Token> {
        s.split_whitespace().map(|w| match w {
            "+" => Token::Op(11), "-" => Token::Op(10), "*" => Token::Op(12), "/" => Token::Op(13),
            "%" => Token::Op(14), "~" => Token::Op(15), "<" => Token::Op(5), ">" => Token::Op(7),
            "<=" => Token::Op(4), ">=" => Token::Op(6), "==" => Token::Op(8), "!=" => Token::Op(9),
            "&" => Token::Op(2), "|" => Token::Op(3),
            _ => Token::Operand(w.to_string()),
        }).collect()
    }
    fn run(s: &str) -> (f64, Evaluator) {
        let t = toks(s);
        let n = t.len();
        let mut ev = Evaluator::new(false);
        let r = ev.evaluate(&t, n, false, &mut |_| None);
        (r, ev)
    }
    #[test]
    fn arith_ops() {
        assert_eq!(run("3 4 +").0, 7.0);
        assert_eq!(run("10 3 -").0, 7.0);
        assert_eq!(run("2 3 *").0, 6.0);
        assert_eq!(run("7 2 /").0, 3.0);
        assert_eq!(run("7 2 %").0, 1.0);
        assert_eq!(run("-7 2 %").0, -1.0);
        assert_eq!(run("5 ~").0, -5.0);
        assert_eq!(run("2.5 2 *").0, 5.0);
    }
    #[test]
    fn cmp_ops() {
        assert_eq!(run("3 4 <").0, 1.0);
        assert_eq!(run("3 4 >").0, 0.0);
        assert_eq!(run("4 4 <=").0, 1.0);
        assert_eq!(run("4 4 ==").0, 1.0);
        assert_eq!(run("1 0 &").0, 0.0);
        assert_eq!(run("1 0 |").0, 1.0);
    }
    #[test]
    fn errors() {
        let (r, ev) = run("1 0 /");
        assert_eq!(r, 0.0); assert_eq!(ev.error, Some(ERR_DIVIDE_BY_ZERO));
        let (r, ev) = run("1 2 3 +");
        assert_eq!(r, 0.0); assert_eq!(ev.error, Some(ERR_SYNTAX));
        let mut ev = Evaluator::new(false);
        assert_eq!(ev.evaluate(&[], 0, false, &mut |_| None), 0.0);
        let t = toks("1");
        let mut ev = Evaluator::new(false);
        assert_eq!(ev.evaluate(&t, 513, false, &mut |_| None), 0.0);
        assert_eq!(ev.error, Some(ERR_OUT_OF_MEMORY));
    }
}
