//! SCDA compiled-script (bytecode) interpreter.
//!
//! Fallout 3 executes the SCDA subrecord of SCPT / QUST / INFO / TERM
//! records — never the SCTX source text. This module is the real
//! interpreter: framing, control flow, expression evaluation and
//! function dispatch were reverse-engineered from the original
//! `Fallout3.exe` (v1.7.0.3) behaviour and validated byte-exactly
//! against all 9,992 SCDA blobs in the six master files
//! (see `~/workspace/openfallout3/phase0/census-scda.md`).
//!
//! Grammar summary (all points corpus-validated):
//! - Instruction = `[op u16][len u16][data len]`. Function calls use
//!   op `0x1000 + fn index`, data = `[u16 param_count][params]`
//!   (some zero-param calls emit empty data instead — both accepted).
//! - `0x1C` is a reference prefix: `[0x1C][ref index u16]` followed by
//!   one complete nested instruction (a call, or a `Set` — the nested
//!   Set's target lives on the prefixed reference).
//! - `0x1D` is the script-header marker (SCPT only, empty data).
//! - `Begin` (0x10): `[blocktype u16][body_size u32][param expr]`;
//!   `body_size` is the exact byte span of the block body and is
//!   verified during decoding. `End` is 0x11.
//! - `Set` (0x15): `[target operand][u16 expr_len][postfix expr]`.
//! - `If` (0x16) / `ElseIf` (0x18): `[u16 skip][u16 expr_len][expr]`;
//!   `Else` (0x17): `[u16 skip]`. `skip` is the number of instructions
//!   in that branch's segment — execution is the original's flat
//!   model: a program counter plus a per-chain "branch taken" flag.
//! - Expressions are postfix (RPN): ASCII number literals, operands,
//!   and ASCII operators (`+ - * / %`, `== != < > <= >=`, `&&`, `||`,
//!   `!` NOT, `~` unary negation). `0x20` is a separator.
//! - Operands: `r`+u16 reference (1-based into the script's combined
//!   SCRO/SCRV reference list), `n`+i32, `z`+f64, `G`+u16 global,
//!   `Z`+u16 form-value (the FormID of a reference-list entry),
//!   `s`/`f`/`l`+u16 local variable (int / float-or-ref / long).
//!   A reference operand may be followed by a variable operand,
//!   forming a `ref.var` chain.
//! - `X` (0x58) is an embedded function call inside an expression:
//!   `[fn u16][u16 args_len][args]`; when `args_len` is 0 there is no
//!   count field, otherwise the args region is `[u16 count][params]`.
//!   A bare reference operand immediately before an `X` call is that
//!   call's subject (verified against SCTX across the corpus).
//! - Function parameters are signature-typed per function (see
//!   [`crate::scda_table`]): generic operands, bare u16 values, axis
//!   bytes (`X`/`Y`/`Z`) and length-prefixed strings.
//!   `ShowMessage` / `ShowWarning` have their own data framing.
//!
//! Unknown function indices never stop execution silently: they are
//! decoded with the generic operand framing when possible and are
//! reported through [`ExecReport::unmodelled`] at run time.

use std::fmt;

use fo3_esm::FormId;

use crate::scda_table::{function_spec, SpecialForm};

// ---------------------------------------------------------------------------
// Values
// ---------------------------------------------------------------------------

/// A script value. Script variables are dynamically typed in the
/// original engine: a slot holds a float or a reference; integers are
/// floats with integral values. Strings only appear as literal
/// parameters (message / animation names), never in variables.
#[derive(Debug, Clone, PartialEq)]
pub enum Value {
    Num(f64),
    Ref(FormId),
    Str(String),
}

impl Value {
    /// Numeric view: references coerce to their FormID (the original
    /// compares references by FormID, and `ref == 0` tests null).
    pub fn as_num(&self) -> f64 {
        match self {
            Value::Num(n) => *n,
            Value::Ref(f) => f.0 as f64,
            Value::Str(_) => 0.0,
        }
    }

    pub fn truthy(&self) -> bool {
        self.as_num() != 0.0
    }
}

impl Default for Value {
    fn default() -> Self {
        Value::Num(0.0)
    }
}

// ---------------------------------------------------------------------------
// Errors
// ---------------------------------------------------------------------------

#[derive(Debug, Clone, PartialEq)]
pub enum ScdaError {
    /// Ran out of bytes in the middle of a structure.
    Truncated { offset: usize, what: &'static str },
    /// An instruction's declared length does not match its content.
    BadFraming { offset: usize, op: u16, detail: String },
    /// An opcode outside the known structural set / call range.
    UnknownOpcode { offset: usize, op: u16 },
    /// An operand lead byte outside the operand alphabet.
    BadOperand { offset: usize, byte: u8 },
    /// An expression token outside the expression alphabet.
    BadExpression { offset: usize, detail: String },
    /// Begin body_size disagrees with the actual Begin..End span.
    BeginSizeMismatch { offset: usize, declared: u32, actual: u32 },
    /// Begin/End blocks are unbalanced.
    UnbalancedBlocks { offset: usize },
    /// An If/ElseIf/Else skip count disagrees with the actual
    /// instruction count of its segment.
    SkipCountMismatch { offset: usize, declared: u16, actual: usize },
    /// A call's argument bytes cannot satisfy the parameter count.
    BadCallArgs { offset: usize, function: u16, detail: String },
}

impl fmt::Display for ScdaError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            ScdaError::Truncated { offset, what } => {
                write!(f, "SCDA truncated at {offset:#x} reading {what}")
            }
            ScdaError::BadFraming { offset, op, detail } => {
                write!(f, "SCDA bad framing at {offset:#x} op {op:#06x}: {detail}")
            }
            ScdaError::UnknownOpcode { offset, op } => {
                write!(f, "SCDA unknown opcode {op:#06x} at {offset:#x}")
            }
            ScdaError::BadOperand { offset, byte } => {
                write!(f, "SCDA bad operand byte {byte:#04x} at {offset:#x}")
            }
            ScdaError::BadExpression { offset, detail } => {
                write!(f, "SCDA bad expression at {offset:#x}: {detail}")
            }
            ScdaError::BeginSizeMismatch { offset, declared, actual } => write!(
                f,
                "SCDA Begin body_size mismatch at {offset:#x}: declared {declared}, actual {actual}"
            ),
            ScdaError::UnbalancedBlocks { offset } => {
                write!(f, "SCDA unbalanced Begin/End at {offset:#x}")
            }
            ScdaError::SkipCountMismatch { offset, declared, actual } => write!(
                f,
                "SCDA skip count mismatch at {offset:#x}: declared {declared}, actual {actual}"
            ),
            ScdaError::BadCallArgs { offset, function, detail } => write!(
                f,
                "SCDA bad call args at {offset:#x} fn {function}: {detail}"
            ),
        }
    }
}

impl std::error::Error for ScdaError {}

// ---------------------------------------------------------------------------
// Operands and expressions
// ---------------------------------------------------------------------------

/// Which storage class a variable operand names. `s` and `l` are the
/// integer classes (short / long), `f` is the float-or-reference
/// class; all three address the same per-script variable slots.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum VarKind {
    Int,
    FloatOrRef,
    Long,
}

/// A decoded operand (a value source, or an assignment target).
#[derive(Debug, Clone, PartialEq)]
pub enum Operand {
    /// `r` + u16: reference-list entry. The stored value is the RAW
    /// bytecode index, which is 1-based (0 = invalid); resolution
    /// subtracts 1 (see `Env::resolve_ref`). (An earlier comment here
    /// claimed the value was stored 0-based — that was wrong and is
    /// what made `activate_block_matches` index the list off by one,
    /// S-CG01DAD-5.)
    Ref(u16),
    /// `r` + u16 followed by a variable operand: that reference's
    /// script variable (its owning script's slot).
    RefVar(u16, VarOperand),
    /// A local variable of the executing script.
    Var(VarOperand),
    /// `G` + u16: a global variable (reference-list entry whose form
    /// is a GLOB record).
    Global(u16),
    /// `Z` + u16: the FormID of a reference-list entry, as a value.
    FormValue(u16),
    /// `n` + i32 integer constant.
    Int(i32),
    /// `z` + f64 float constant.
    Float(f64),
    /// A length-prefixed string parameter (message / file / name).
    Str(String),
    /// An axis parameter byte: b'X' / b'Y' / b'Z'.
    Axis(u8),
    /// A bare u16 parameter (actor-value index, enum, stat index...).
    RawU16(u16),
    /// An embedded `X` function call used as an argument value.
    Call(Box<CallExpr>),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct VarOperand {
    pub kind: VarKind,
    /// 1-based SLSD index as stored in the bytecode.
    pub index: u16,
}

/// An embedded (`X`) function call inside an expression or argument.
#[derive(Debug, Clone, PartialEq)]
pub struct CallExpr {
    pub subject: Option<Box<Operand>>,
    pub function: u16,
    pub args: Vec<Operand>,
    /// The parameter count as stored (ShowMessage/ShowWarning carry
    /// their substitution operands separately in `args`).
    pub special: SpecialForm,
    /// ShowMessage display time (seconds); 0.0 otherwise.
    pub display_time: f32,
}

/// One token of a postfix expression.
#[derive(Debug, Clone, PartialEq)]
pub enum ExprToken {
    Push(Operand),
    Call(CallExpr),
    Op(OpKind),
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum OpKind {
    Add,
    Sub,
    Mul,
    Div,
    Mod,
    Eq,
    Ne,
    Lt,
    Gt,
    Le,
    Ge,
    And,
    Or,
    Not,
    Neg,
}

/// A decoded postfix expression.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Expr {
    pub tokens: Vec<ExprToken>,
}

// ---------------------------------------------------------------------------
// Statements and programs
// ---------------------------------------------------------------------------

/// How a call's subject (the reference it runs on) is determined.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subject {
    /// No 0x1C prefix: the script's own reference (or the player for
    /// quest scripts, per the original's rules).
    This,
    /// 0x1C prefix: reference-list entry (0-based).
    Ref(u16),
}

#[derive(Debug, Clone, PartialEq)]
pub struct CallStmt {
    pub subject: Subject,
    pub function: u16,
    pub args: Vec<Operand>,
    pub special: SpecialForm,
    pub display_time: f32,
}

/// One flat statement inside a block body (or at top level for
/// result scripts). If/ElseIf/Else/EndIf stay flat, mirroring the
/// original interpreter's program-counter + skip-count model.
#[derive(Debug, Clone, PartialEq)]
pub enum Stmt {
    Set {
        subject: Subject,
        target: Operand,
        expr: Expr,
    },
    If {
        cond: Expr,
        skip: u16,
    },
    ElseIf {
        cond: Expr,
        skip: u16,
    },
    Else {
        skip: u16,
    },
    EndIf,
    Call(CallStmt),
    Return,
}

/// A `Begin ... End` block.
#[derive(Debug, Clone, PartialEq)]
pub struct Block {
    pub block_type: u16,
    pub params: Vec<Operand>,
    pub body: Vec<Stmt>,
}

/// A fully decoded SCDA program.
#[derive(Debug, Clone, PartialEq, Default)]
pub struct Program {
    /// True when the 0x1D script-header marker was present (SCPT).
    pub has_header: bool,
    pub blocks: Vec<Block>,
    /// Statements outside any block (INFO / TERM / QUST stage result
    /// scripts execute top-to-bottom).
    pub top_level: Vec<Stmt>,
}

/// The block-type constant for `Begin GameMode` etc. Names follow
/// the SCTX block names; values are data-voted from the corpus.
pub mod block_type {
    pub const GAME_MODE: u16 = 0;
    pub const MENU_MODE: u16 = 1;
    pub const ON_ACTIVATE: u16 = 2;
    pub const ON_ADD: u16 = 3;
    pub const ON_EQUIP: u16 = 4;
    pub const ON_UNEQUIP: u16 = 5;
    pub const ON_DROP: u16 = 6;
    pub const SAY_TO_DONE: u16 = 7;
    pub const ON_HIT: u16 = 8;
    pub const ON_HIT_WITH: u16 = 9;
    pub const ON_DEATH: u16 = 10;
    pub const ON_COMBAT_END: u16 = 12;
    pub const ON_PACKAGE_START: u16 = 15;
    pub const ON_PACKAGE_END: u16 = 16;
    pub const SCRIPT_EFFECT_START: u16 = 17;
    pub const SCRIPT_EFFECT_FINISH: u16 = 18;
    pub const SCRIPT_EFFECT_UPDATE: u16 = 19;
    pub const ON_PACKAGE_CHANGE: u16 = 20;
    pub const ON_LOAD: u16 = 21;
    pub const ON_TRIGGER: u16 = 24;
    pub const ON_START_COMBAT: u16 = 25;
    pub const ON_TRIGGER_ENTER: u16 = 26;
    pub const ON_TRIGGER_LEAVE: u16 = 27;
    pub const ON_ACTOR_EQUIP: u16 = 28;
    pub const ON_ACTOR_UNEQUIP: u16 = 29;
    pub const ON_OPEN: u16 = 31;
    pub const ON_GRAB: u16 = 33;
    pub const ON_RELEASE: u16 = 34;
    pub const ON_DESTRUCTION_STAGE_CHANGE: u16 = 35;
}

/// Parameter kinds in a function's signature (see `scda_table`).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ParamKind {
    /// A generic operand.
    Op,
    /// A bare u16.
    U16,
    /// A single axis byte (b'X' / b'Y' / b'Z').
    Axis,
    /// A length-prefixed string.
    Str,
}

// ---------------------------------------------------------------------------
// Decoder
// ---------------------------------------------------------------------------

const OP_BEGIN: u16 = 0x10;
const OP_END: u16 = 0x11;
const OP_SET: u16 = 0x15;
const OP_IF: u16 = 0x16;
const OP_ELSE: u16 = 0x17;
const OP_ELSEIF: u16 = 0x18;
const OP_ENDIF: u16 = 0x19;
const OP_REF_PREFIX: u16 = 0x1C;
const OP_HEADER: u16 = 0x1D;
const OP_RETURN: u16 = 0x1E;

/// Block types whose Begin parameter region is always empty
/// (corpus-verified: the parameter count word is never emitted).
fn block_type_has_params(block_type: u16) -> bool {
    !matches!(
        block_type,
        block_type::GAME_MODE
            | block_type::ON_COMBAT_END
            | block_type::SCRIPT_EFFECT_START
            | block_type::SCRIPT_EFFECT_FINISH
            | block_type::SCRIPT_EFFECT_UPDATE
            | block_type::ON_LOAD
            | block_type::ON_OPEN
            | block_type::ON_GRAB
            | block_type::ON_RELEASE
    )
}

struct Cursor<'a> {
    bytes: &'a [u8],
    pos: usize,
    base: usize,
}

impl<'a> Cursor<'a> {
    fn new(bytes: &'a [u8], base: usize) -> Self {
        Cursor { bytes, pos: 0, base }
    }
    fn remaining(&self) -> usize {
        self.bytes.len() - self.pos
    }
    fn offset(&self) -> usize {
        self.base + self.pos
    }
    fn u8(&mut self, what: &'static str) -> Result<u8, ScdaError> {
        if self.remaining() < 1 {
            return Err(ScdaError::Truncated { offset: self.offset(), what });
        }
        let v = self.bytes[self.pos];
        self.pos += 1;
        Ok(v)
    }
    fn u16(&mut self, what: &'static str) -> Result<u16, ScdaError> {
        if self.remaining() < 2 {
            return Err(ScdaError::Truncated { offset: self.offset(), what });
        }
        let v = u16::from_le_bytes([self.bytes[self.pos], self.bytes[self.pos + 1]]);
        self.pos += 2;
        Ok(v)
    }
    fn u32(&mut self, what: &'static str) -> Result<u32, ScdaError> {
        if self.remaining() < 4 {
            return Err(ScdaError::Truncated { offset: self.offset(), what });
        }
        let mut b = [0u8; 4];
        b.copy_from_slice(&self.bytes[self.pos..self.pos + 4]);
        self.pos += 4;
        Ok(u32::from_le_bytes(b))
    }
    fn i32(&mut self, what: &'static str) -> Result<i32, ScdaError> {
        Ok(self.u32(what)? as i32)
    }
    fn f32(&mut self, what: &'static str) -> Result<f32, ScdaError> {
        Ok(f32::from_bits(self.u32(what)?))
    }
    fn f64(&mut self, what: &'static str) -> Result<f64, ScdaError> {
        if self.remaining() < 8 {
            return Err(ScdaError::Truncated { offset: self.offset(), what });
        }
        let mut b = [0u8; 8];
        b.copy_from_slice(&self.bytes[self.pos..self.pos + 8]);
        self.pos += 8;
        Ok(f64::from_le_bytes(b))
    }
    fn take(&mut self, n: usize, what: &'static str) -> Result<&'a [u8], ScdaError> {
        if self.remaining() < n {
            return Err(ScdaError::Truncated { offset: self.offset(), what });
        }
        let s = &self.bytes[self.pos..self.pos + n];
        self.pos += n;
        Ok(s)
    }
    fn peek(&self) -> Option<u8> {
        self.bytes.get(self.pos).copied()
    }
}

fn var_kind(byte: u8) -> Option<VarKind> {
    match byte {
        b's' => Some(VarKind::Int),
        b'f' => Some(VarKind::FloatOrRef),
        b'l' => Some(VarKind::Long),
        _ => None,
    }
}

/// Parse one operand at the cursor. When `fold_chain` is true, a
/// reference operand followed by a variable operand is folded into
/// a `ref.var` chain (expression semantics — always true there).
/// When false, both readings are left to the caller's backtracking
/// (see `operand_candidates`).
fn parse_operand(cur: &mut Cursor, fold_chain: bool) -> Result<Operand, ScdaError> {
    let start = cur.offset();
    let lead = cur.u8("operand")?;
    match lead {
        b'r' => {
            let idx = cur.u16("reference index")?;
            if fold_chain {
                if let Some(kind) = cur.peek().and_then(var_kind) {
                    cur.pos += 1;
                    let vi = cur.u16("ref.var index")?;
                    return Ok(Operand::RefVar(idx, VarOperand { kind, index: vi }));
                }
            }
            Ok(Operand::Ref(idx))
        }
        b'n' => Ok(Operand::Int(cur.i32("int constant")?)),
        b'z' => Ok(Operand::Float(cur.f64("float constant")?)),
        b'G' => Ok(Operand::Global(cur.u16("global index")?)),
        b'Z' => Ok(Operand::FormValue(cur.u16("form-value index")?)),
        b's' | b'f' | b'l' => {
            let kind = var_kind(lead).unwrap();
            Ok(Operand::Var(VarOperand { kind, index: cur.u16("variable index")? }))
        }
        b'X' => {
            let call = parse_embedded_call(cur)?;
            Ok(Operand::Call(Box::new(call)))
        }
        _ => Err(ScdaError::BadOperand { offset: start, byte: lead }),
    }
}

/// Candidate parses for one generic operand in an argument list.
/// A reference operand yields two candidates when followed by a
/// variable operand (chain reading first, then the split reading);
/// the caller's exact-count/exact-length backtracking decides.
fn operand_candidates(bytes: &[u8], pos: usize, base: usize) -> Vec<(Operand, usize)> {
    let mut out = Vec::new();
    if pos >= bytes.len() {
        return out;
    }
    if bytes[pos] == b'r' && pos + 3 <= bytes.len() {
        let idx = u16::from_le_bytes([bytes[pos + 1], bytes[pos + 2]]);
        if pos + 3 < bytes.len() {
            if let Some(kind) = var_kind(bytes[pos + 3]) {
                if pos + 6 <= bytes.len() {
                    let vi = u16::from_le_bytes([bytes[pos + 4], bytes[pos + 5]]);
                    out.push((Operand::RefVar(idx, VarOperand { kind, index: vi }), pos + 6));
                }
            }
        }
        out.push((Operand::Ref(idx), pos + 3));
        return out;
    }
    let mut cur = Cursor { bytes, pos, base };
    if let Ok(op) = parse_operand(&mut cur, false) {
        out.push((op, cur.pos));
    }
    out
}

/// Parse a `[u16 count][params]` region (or the empty region) for a
/// call, honouring the function's signature spec. Consumes the whole
/// region exactly and yields exactly `count` arguments.
fn parse_params(
    region: &[u8],
    base: usize,
    function: u16,
) -> Result<(Vec<Operand>, SpecialForm, f32), ScdaError> {
    let spec = function_spec(function);
    let special = spec.map(|s| s.special).unwrap_or(SpecialForm::None);
    match special {
        SpecialForm::ShowMessage | SpecialForm::ShowWarning => {
            return parse_message_params(region, base, function, special);
        }
        SpecialForm::None => {}
    }
    if region.is_empty() {
        return Ok((Vec::new(), SpecialForm::None, 0.0));
    }
    if region.len() < 2 {
        return Err(ScdaError::BadCallArgs {
            offset: base,
            function,
            detail: "param region shorter than count field".into(),
        });
    }
    let count = u16::from_le_bytes([region[0], region[1]]) as usize;
    // Parameter framing candidates, tried in order. The signature
    // spec applies when the call carries the full parameter set; the
    // original compiler also omits optional trailing parameters
    // (spec-prefix framing) and a few calls carry one extra operand
    // (spec + generic tail). The generic all-operand framing is the
    // final fallback. Exactly one candidate must consume the region
    // byte-exactly with exactly `count` arguments.
    let spec_params: &[ParamKind] = spec.map(|s| s.params).unwrap_or(&[]);
    let body = &region[2..];
    let mut candidates: Vec<Vec<ParamKind>> = Vec::new();
    if !spec_params.is_empty() {
        if count == spec_params.len() {
            candidates.push(spec_params.to_vec());
        } else if count > spec_params.len() {
            let mut extended = spec_params.to_vec();
            extended.resize(count, ParamKind::Op);
            candidates.push(extended);
        } else {
            candidates.push(spec_params[..count].to_vec());
        }
    }
    candidates.push(Vec::new());
    for params in &candidates {
        let mut failed = vec![false; (body.len() + 1) * (count + 1)];
        if let Some(args) = parse_args_rec(body, 0, 0, count, params, &mut failed) {
            return Ok((args, SpecialForm::None, 0.0));
        }
    }
    Err(ScdaError::BadCallArgs {
        offset: base,
        function,
        detail: format!("could not parse {count} params from {} bytes", body.len()),
    })
}

fn parse_args_rec(
    body: &[u8],
    pos: usize,
    argi: usize,
    count: usize,
    params: &[ParamKind],
    failed: &mut [bool],
) -> Option<Vec<Operand>> {
    if argi == count {
        return if pos == body.len() { Some(Vec::new()) } else { None };
    }
    let key = pos * (count + 1) + argi;
    if failed[key] {
        return None;
    }
    let kind = if params.is_empty() { ParamKind::Op } else { params[argi] };
    let mut candidates: Vec<(Operand, usize)> = Vec::new();
    match kind {
        ParamKind::U16 => {
            if pos + 2 <= body.len() {
                candidates.push((
                    Operand::RawU16(u16::from_le_bytes([body[pos], body[pos + 1]])),
                    pos + 2,
                ));
            }
        }
        ParamKind::Axis => {
            if pos < body.len() && matches!(body[pos], b'X' | b'Y' | b'Z') {
                candidates.push((Operand::Axis(body[pos]), pos + 1));
            }
        }
        ParamKind::Str => {
            if pos + 2 <= body.len() {
                let len = u16::from_le_bytes([body[pos], body[pos + 1]]) as usize;
                if pos + 2 + len <= body.len() {
                    let s = String::from_utf8_lossy(&body[pos + 2..pos + 2 + len]).into_owned();
                    candidates.push((Operand::Str(s), pos + 2 + len));
                }
            }
        }
        ParamKind::Op => {
            candidates = operand_candidates(body, pos, 0);
        }
    }
    for (op, npos) in candidates {
        if let Some(mut rest) = parse_args_rec(body, npos, argi + 1, count, params, failed) {
            let mut v = vec![op];
            v.append(&mut rest);
            return Some(v);
        }
    }
    failed[key] = true;
    None
}

/// ShowMessage / ShowWarning framing:
/// `[u16 count = 1][first param][u16 sub_count][sub operands]`
/// plus, for ShowMessage only, a trailing f32 display time.
fn parse_message_params(
    region: &[u8],
    base: usize,
    function: u16,
    special: SpecialForm,
) -> Result<(Vec<Operand>, SpecialForm, f32), ScdaError> {
    let mut cur = Cursor::new(region, base);
    let _count = cur.u16("message param count")?;
    let first = match special {
        SpecialForm::ShowMessage => parse_operand(&mut cur, true)?,
        SpecialForm::ShowWarning => {
            let len = cur.u16("warning string length")? as usize;
            let raw = cur.take(len, "warning string")?;
            Operand::Str(String::from_utf8_lossy(raw).into_owned())
        }
        SpecialForm::None => unreachable!(),
    };
    let sub_count = cur.u16("message substitution count")? as usize;
    let mut args = vec![first];
    for _ in 0..sub_count {
        args.push(parse_operand(&mut cur, true)?);
    }
    let display_time = if special == SpecialForm::ShowMessage {
        cur.f32("message display time")?
    } else {
        0.0
    };
    if cur.remaining() != 0 {
        return Err(ScdaError::BadCallArgs {
            offset: base,
            function,
            detail: format!("{} trailing bytes in message params", cur.remaining()),
        });
    }
    Ok((args, special, display_time))
}

/// Parse an embedded `X` call; the cursor sits on the `X` byte.
fn parse_embedded_call(cur: &mut Cursor) -> Result<CallExpr, ScdaError> {
    let start = cur.offset();
    let _x = cur.u8("embedded call marker")?;
    let raw_fn = cur.u16("embedded call function")?;
    if !(0x1000..0x2000).contains(&raw_fn) {
        return Err(ScdaError::BadExpression {
            offset: start,
            detail: format!("embedded call fn word {raw_fn:#06x} is not a call"),
        });
    }
    let function = raw_fn - 0x1000;
    let args_len = cur.u16("embedded call args length")? as usize;
    let region = cur.take(args_len, "embedded call args")?;
    let (args, special, display_time) = if args_len == 0 {
        (Vec::new(), SpecialForm::None, 0.0)
    } else {
        parse_params(region, start + 5, function)?
    };
    Ok(CallExpr { subject: None, function, args, special, display_time })
}

/// Parse a postfix expression region.
fn parse_expr(bytes: &[u8], base: usize) -> Result<Expr, ScdaError> {
    let mut cur = Cursor::new(bytes, base);
    let mut tokens: Vec<ExprToken> = Vec::new();
    while cur.remaining() > 0 {
        let pos = cur.pos;
        let t = bytes[pos];
        match t {
            b' ' => {
                cur.pos += 1;
            }
            b'0'..=b'9' | b'.' => {
                let mut end = pos;
                while end < bytes.len()
                    && (bytes[end].is_ascii_digit() || bytes[end] == b'.')
                {
                    end += 1;
                }
                let text = std::str::from_utf8(&bytes[pos..end]).unwrap_or("0");
                let value: f64 = text.parse().map_err(|_| ScdaError::BadExpression {
                    offset: base + pos,
                    detail: format!("bad number literal {text:?}"),
                })?;
                tokens.push(ExprToken::Push(Operand::Float(value)));
                cur.pos = end;
            }
            b'+' => {
                tokens.push(ExprToken::Op(OpKind::Add));
                cur.pos += 1;
            }
            b'-' => {
                tokens.push(ExprToken::Op(OpKind::Sub));
                cur.pos += 1;
            }
            b'*' => {
                tokens.push(ExprToken::Op(OpKind::Mul));
                cur.pos += 1;
            }
            b'/' => {
                tokens.push(ExprToken::Op(OpKind::Div));
                cur.pos += 1;
            }
            b'%' => {
                tokens.push(ExprToken::Op(OpKind::Mod));
                cur.pos += 1;
            }
            b'~' => {
                tokens.push(ExprToken::Op(OpKind::Neg));
                cur.pos += 1;
            }
            b'=' => {
                if bytes.get(pos + 1) == Some(&b'=') {
                    tokens.push(ExprToken::Op(OpKind::Eq));
                    cur.pos += 2;
                } else {
                    return Err(ScdaError::BadExpression {
                        offset: base + pos,
                        detail: "single '=' in expression".into(),
                    });
                }
            }
            b'!' => {
                if bytes.get(pos + 1) == Some(&b'=') {
                    tokens.push(ExprToken::Op(OpKind::Ne));
                    cur.pos += 2;
                } else {
                    tokens.push(ExprToken::Op(OpKind::Not));
                    cur.pos += 1;
                }
            }
            b'<' => {
                if bytes.get(pos + 1) == Some(&b'=') {
                    tokens.push(ExprToken::Op(OpKind::Le));
                    cur.pos += 2;
                } else {
                    tokens.push(ExprToken::Op(OpKind::Lt));
                    cur.pos += 1;
                }
            }
            b'>' => {
                if bytes.get(pos + 1) == Some(&b'=') {
                    tokens.push(ExprToken::Op(OpKind::Ge));
                    cur.pos += 2;
                } else {
                    tokens.push(ExprToken::Op(OpKind::Gt));
                    cur.pos += 1;
                }
            }
            b'&' => {
                if bytes.get(pos + 1) == Some(&b'&') {
                    tokens.push(ExprToken::Op(OpKind::And));
                    cur.pos += 2;
                } else {
                    return Err(ScdaError::BadExpression {
                        offset: base + pos,
                        detail: "single '&' in expression".into(),
                    });
                }
            }
            b'|' => {
                if bytes.get(pos + 1) == Some(&b'|') {
                    tokens.push(ExprToken::Op(OpKind::Or));
                    cur.pos += 2;
                } else {
                    return Err(ScdaError::BadExpression {
                        offset: base + pos,
                        detail: "single '|' in expression".into(),
                    });
                }
            }
            b'X' => {
                let mut call = parse_embedded_call(&mut cur)?;
                // A bare reference operand immediately before the
                // call is the call's subject (Ref.Function form).
                if let Some(ExprToken::Push(Operand::Ref(idx))) = tokens.last() {
                    let idx = *idx;
                    tokens.pop();
                    call.subject = Some(Box::new(Operand::Ref(idx)));
                }
                tokens.push(ExprToken::Call(call));
            }
            b'r' | b'n' | b'z' | b'G' | b'Z' | b's' | b'f' | b'l' => {
                let op = parse_operand(&mut cur, true)?;
                tokens.push(ExprToken::Push(op));
            }
            _ => {
                return Err(ScdaError::BadExpression {
                    offset: base + pos,
                    detail: format!("unexpected byte {t:#04x} in expression"),
                });
            }
        }
    }
    Ok(Expr { tokens })
}

fn parse_generic_region(region: &[u8], base: usize) -> Result<Vec<Operand>, ScdaError> {
    if region.is_empty() {
        return Ok(Vec::new());
    }
    if region.len() < 2 {
        return Err(ScdaError::BadFraming {
            offset: base,
            op: OP_BEGIN,
            detail: "Begin param region shorter than count field".into(),
        });
    }
    let count = u16::from_le_bytes([region[0], region[1]]) as usize;
    let body = &region[2..];
    let mut failed = vec![false; (body.len() + 1) * (count + 1)];
    parse_args_rec(body, 0, 0, count, &[], &mut failed).ok_or(ScdaError::BadFraming {
        offset: base,
        op: OP_BEGIN,
        detail: format!("could not parse {count} Begin params from {} bytes", body.len()),
    })
}

fn parse_call_stmt(
    function: u16,
    data: &[u8],
    base: usize,
    subject: Subject,
) -> Result<Stmt, ScdaError> {
    let (args, special, display_time) = parse_params(data, base, function)?;
    Ok(Stmt::Call(CallStmt { subject, function, args, special, display_time }))
}

fn parse_set_stmt(data: &[u8], base: usize, subject: Subject) -> Result<Stmt, ScdaError> {
    let mut cur = Cursor::new(data, base);
    let target = parse_operand(&mut cur, true)?;
    let expr_len = cur.u16("set expression length")? as usize;
    let expr_bytes = cur.take(expr_len, "set expression")?;
    let expr = parse_expr(expr_bytes, base + cur.pos - expr_len)?;
    if cur.remaining() != 0 {
        return Err(ScdaError::BadFraming {
            offset: base,
            op: OP_SET,
            detail: format!("{} trailing bytes in Set data", cur.remaining()),
        });
    }
    Ok(Stmt::Set { subject, target, expr })
}

fn parse_cond_stmt(data: &[u8], base: usize, is_elseif: bool) -> Result<Stmt, ScdaError> {
    let mut cur = Cursor::new(data, base);
    let skip = cur.u16("branch skip count")?;
    let expr_len = cur.u16("branch expression length")? as usize;
    let expr_bytes = cur.take(expr_len, "branch expression")?;
    let expr = parse_expr(expr_bytes, base + cur.pos - expr_len)?;
    if cur.remaining() != 0 {
        return Err(ScdaError::BadFraming {
            offset: base,
            op: if is_elseif { OP_ELSEIF } else { OP_IF },
            detail: format!("{} trailing bytes in branch data", cur.remaining()),
        });
    }
    if is_elseif {
        Ok(Stmt::ElseIf { cond: expr, skip })
    } else {
        Ok(Stmt::If { cond: expr, skip })
    }
}

/// Validate every If/ElseIf/Else skip count in one flat statement
/// list against the actual segment lengths (the original's own
/// counting: every instruction in the segment, nested ones included).
fn validate_skips(stmts: &[Stmt], base: usize) -> Result<(), ScdaError> {
    for (i, stmt) in stmts.iter().enumerate() {
        let declared = match stmt {
            Stmt::If { skip, .. } | Stmt::ElseIf { skip, .. } | Stmt::Else { skip } => *skip,
            _ => continue,
        };
        let mut depth = 0usize;
        let mut j = i + 1;
        while j < stmts.len() {
            match &stmts[j] {
                Stmt::If { .. } => depth += 1,
                Stmt::EndIf => {
                    if depth == 0 {
                        break;
                    }
                    depth -= 1;
                }
                Stmt::ElseIf { .. } | Stmt::Else { .. } => {
                    if depth == 0 {
                        break;
                    }
                }
                _ => {}
            }
            j += 1;
        }
        let actual = j - (i + 1);
        if actual != declared as usize {
            return Err(ScdaError::SkipCountMismatch {
                offset: base + i,
                declared,
                actual,
            });
        }
    }
    Ok(())
}

struct OpenBlock {
    offset: usize,
    body_start: usize,
    declared_size: u32,
    block_type: u16,
    params: Vec<Operand>,
    body: Vec<Stmt>,
}

/// Decode and fully validate an SCDA blob. On success the blob was
/// consumed byte-exactly: framing, Begin body sizes, Begin/End
/// balance and every branch skip count all check out.
pub fn decode(bytes: &[u8]) -> Result<Program, ScdaError> {
    let mut program = Program::default();
    let mut stack: Vec<OpenBlock> = Vec::new();
    let mut pos = 0usize;
    while pos < bytes.len() {
        let offset = pos;
        if bytes.len() - pos < 4 {
            return Err(ScdaError::Truncated { offset, what: "instruction header" });
        }
        let op = u16::from_le_bytes([bytes[pos], bytes[pos + 1]]);
        let word2 = u16::from_le_bytes([bytes[pos + 2], bytes[pos + 3]]);

        if op == OP_REF_PREFIX {
            // [0x1C][ref index u16][nested op u16][nested len u16][data]
            if bytes.len() - pos < 8 {
                return Err(ScdaError::Truncated { offset, what: "ref-prefixed instruction" });
            }
            let nlen =
                u16::from_le_bytes([bytes[pos + 6], bytes[pos + 7]]) as usize;
            if bytes.len() - (pos + 8) < nlen {
                return Err(ScdaError::Truncated { offset, what: "ref-prefixed instruction data" });
            }
            let nop = u16::from_le_bytes([bytes[pos + 4], bytes[pos + 5]]);
            let ndata = &bytes[pos + 8..pos + 8 + nlen];
            let subject = Subject::Ref(word2);
            let stmt = if (0x1000..0x2000).contains(&nop) {
                parse_call_stmt(nop - 0x1000, ndata, offset + 8, subject)?
            } else if nop == OP_SET {
                parse_set_stmt(ndata, offset + 8, subject)?
            } else {
                return Err(ScdaError::BadFraming {
                    offset,
                    op,
                    detail: format!("ref prefix nests non-call opcode {nop:#06x}"),
                });
            };
            match stack.last_mut() {
                Some(b) => b.body.push(stmt),
                None => program.top_level.push(stmt),
            }
            pos += 8 + nlen;
            continue;
        }

        let len = word2 as usize;
        if bytes.len() - (pos + 4) < len {
            return Err(ScdaError::Truncated { offset, what: "instruction data" });
        }
        let data = &bytes[pos + 4..pos + 4 + len];
        let base = pos + 4;

        match op {
            OP_HEADER => {
                if len != 0 {
                    return Err(ScdaError::BadFraming {
                        offset,
                        op,
                        detail: "script-header marker with non-empty data".into(),
                    });
                }
                program.has_header = true;
            }
            OP_BEGIN => {
                if len < 6 {
                    return Err(ScdaError::BadFraming {
                        offset,
                        op,
                        detail: "Begin data shorter than 6 bytes".into(),
                    });
                }
                let block_type = u16::from_le_bytes([data[0], data[1]]);
                let declared_size = u32::from_le_bytes([data[2], data[3], data[4], data[5]]);
                let region = &data[6..];
                let params = if block_type_has_params(block_type) {
                    parse_generic_region(region, base + 6)?
                } else {
                    if !region.is_empty() {
                        return Err(ScdaError::BadFraming {
                            offset,
                            op,
                            detail: format!(
                                "paramless block type {block_type} carries {} param bytes",
                                region.len()
                            ),
                        });
                    }
                    Vec::new()
                };
                stack.push(OpenBlock {
                    offset,
                    body_start: pos + 4 + len,
                    declared_size,
                    block_type,
                    params,
                    body: Vec::new(),
                });
            }
            OP_END => {
                let open = stack.pop().ok_or(ScdaError::UnbalancedBlocks { offset })?;
                let actual = (pos + 4 - open.body_start) as u32;
                if actual != open.declared_size {
                    return Err(ScdaError::BeginSizeMismatch {
                        offset: open.offset,
                        declared: open.declared_size,
                        actual,
                    });
                }
                validate_skips(&open.body, open.offset)?;
                program.blocks.push(Block {
                    block_type: open.block_type,
                    params: open.params,
                    body: open.body,
                });
            }
            _ => {
                let stmt = match op {
                    _ if (0x1000..0x2000).contains(&op) => {
                        parse_call_stmt(op - 0x1000, data, base, Subject::This)?
                    }
                    OP_SET => parse_set_stmt(data, base, Subject::This)?,
                    OP_IF => parse_cond_stmt(data, base, false)?,
                    OP_ELSEIF => parse_cond_stmt(data, base, true)?,
                    OP_ELSE => {
                        if len != 2 {
                            return Err(ScdaError::BadFraming {
                                offset,
                                op,
                                detail: "Else data is not a single u16".into(),
                            });
                        }
                        Stmt::Else { skip: u16::from_le_bytes([data[0], data[1]]) }
                    }
                    OP_ENDIF => Stmt::EndIf,
                    OP_RETURN => Stmt::Return,
                    _ => return Err(ScdaError::UnknownOpcode { offset, op }),
                };
                match stack.last_mut() {
                    Some(b) => b.body.push(stmt),
                    None => program.top_level.push(stmt),
                }
            }
        }
        pos += 4 + len;
    }
    if let Some(open) = stack.last() {
        return Err(ScdaError::UnbalancedBlocks { offset: open.offset });
    }
    validate_skips(&program.top_level, 0)?;
    Ok(program)
}

// ---------------------------------------------------------------------------
// Executor
// ---------------------------------------------------------------------------

use crate::vm::ScriptVm;
use std::collections::HashMap;

/// The player reference FormID.
pub const PLAYER: FormId = FormId(0x14);

/// 参照リスト (SCRO/SCRV 統一リスト) の 1 要素。原典では
/// バイトコードの参照インデックス (1 起点) はこの統一
/// リストを指し、SCRV 要素は「そのインデックスの参照型
/// ローカル変数の現在値」を意味する (F-24 センサス C-11:
/// 実データの GenericControlPodScript / MS16 ポッドで
/// 実証。従来は SCRV を FormID と誤読していた)。
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum RefEntry {
    /// SCRO: 固定の FormID。
    Form(FormId),
    /// SCRV: 参照型ローカル変数のインデックス。
    Var(u16),
}

/// レコードの (ref_objects, ref_vars) から実行用の参照
/// リストを組み立てる。
pub fn ref_entries(objects: &[FormId], vars: &[Option<u16>]) -> Vec<RefEntry> {
    objects
        .iter()
        .enumerate()
        .map(|(i, f)| match vars.get(i).copied().flatten() {
            Some(v) => RefEntry::Var(v),
            None => RefEntry::Form(*f),
        })
        .collect()
}

/// Execution context supplied by the caller (the engine event
/// layer): everything the bytecode addresses but does not carry.
#[derive(Debug, Clone, Default)]
pub struct ScriptContext {
    /// The script's reference list (SCRO/SCRV order, combined).
    /// Bytecode indices are 1-based into this list.
    pub refs: Vec<RefEntry>,
    /// The reference the script is attached to (object scripts), or
    /// the quest itself (quest scripts).
    pub self_ref: Option<FormId>,
    /// The action reference for the current event (OnActivate etc.).
    pub action_ref: Option<FormId>,
}

/// SCDA の AV 読み取りで、VM の疎ストアに未記録の AV へ与える値。
///
/// 原典の GetActorValue worker (FUN_0050ef90) はアクター自身の AV
/// 状態を読むため、生存アクターの AV は常に定義済みであり
/// 「未記録 = 0」という意味論は原典に無い。部位コンディション AV
/// (25..=31、BPTD の BPND が部位ごとに割り当てる) は部位の残り
/// 体力の百分率 (0 = 負傷不能化、100 = 無傷) で、未記録は
/// 「部位ダメージの記録が無い = 無傷」を意味するため 100 が
/// 正しい既定値になる。実 ESM の SCTX による裏付け:
/// MS03script (0x0002D271) は 6 部位の `== 0 / != 0` を負傷判定に
/// 使い、MS14PowerArmorScript (0x0007836F) は `<= 25` の閾値で
/// 参照する。CGTutorialSCRIPT (0x00059C86) は同じ 6 値が
/// `<= 0` のときだけ setstage CGTutorial 210 するため、既定
/// 0.0 では無傷の新生児でも発火してしまう (Step 16B で是正)。
/// それ以外の AV の未記録は従来どおり 0.0。
fn unset_actor_value_default(av: u16) -> f64 {
    match av {
        25..=31 => 100.0,
        _ => 0.0,
    }
}

/// Persistent variable storage for one script instance. Slot `i`
/// holds SLSD index `i + 1`; slots auto-grow (result scripts and
/// dialogue scripts do not carry an SLSD table of their own).
#[derive(Debug, Clone, Default)]
pub struct ScriptInstance {
    pub vars: Vec<Value>,
}

impl ScriptInstance {
    pub fn new(var_count: usize) -> Self {
        ScriptInstance { vars: vec![Value::Num(0.0); var_count] }
    }
    pub fn get(&self, index1: u16) -> Value {
        if index1 == 0 {
            return Value::Num(0.0);
        }
        self.vars.get((index1 - 1) as usize).cloned().unwrap_or_default()
    }
    pub fn set(&mut self, index1: u16, value: Value) {
        if index1 == 0 {
            return;
        }
        let i = (index1 - 1) as usize;
        if i >= self.vars.len() {
            self.vars.resize(i + 1, Value::Num(0.0));
        }
        self.vars[i] = value;
    }
}

/// One explicitly-recorded seam outcome: a call that was dispatched
/// but whose game-system effect is not modelled in `ScriptVm`.
/// Seams are never silent — every one lands here.
#[derive(Debug, Clone, PartialEq)]
pub struct SeamCall {
    pub function: u16,
    pub name: &'static str,
    pub subject: Option<FormId>,
    /// Why the effect is a seam (which store/system is missing).
    pub reason: &'static str,
}

/// Outcome of executing a statement list / block / program.
#[derive(Debug, Clone, Default)]
pub struct ExecReport {
    pub statements_executed: usize,
    /// Calls whose effect was applied to `ScriptVm` state.
    pub modelled_calls: usize,
    /// Calls dispatched to an explicit seam (see `seams`).
    pub seam_calls: Vec<SeamCall>,
    /// Calls to function indices with no table entry at all.
    /// Must stay 0 over real data.
    pub unknown_functions: Vec<u16>,
    /// Operands whose reference-list index did not resolve.
    pub unresolved_operands: usize,
    /// Execution stopped at a Return statement.
    pub returned: bool,
}

struct Env<'a> {
    vm: &'a mut ScriptVm,
    ctx: &'a ScriptContext,
    instance: &'a mut ScriptInstance,
    report: ExecReport,
}

impl<'a> Env<'a> {
    /// Resolve a 1-based reference-list index.
    fn resolve_ref(&mut self, index1: u16) -> Option<FormId> {
        if index1 == 0 {
            self.report.unresolved_operands += 1;
            return None;
        }
        match self.ctx.refs.get((index1 - 1) as usize) {
            Some(RefEntry::Form(f)) => Some(*f),
            Some(RefEntry::Var(var_index)) => {
                // SCRV 要素: 参照型ローカル変数の現在値が
                // 実際の参照 (F-24)。
                match self.instance.get(*var_index) {
                    Value::Ref(f) => Some(f),
                    Value::Num(n) if n != 0.0 => Some(FormId(n as u32)),
                    _ => {
                        self.report.unresolved_operands += 1;
                        None
                    }
                }
            }
            None => {
                self.report.unresolved_operands += 1;
                None
            }
        }
    }

    fn subject_form(&mut self, subject: Subject) -> Option<FormId> {
        match subject {
            Subject::This => self.ctx.self_ref,
            Subject::Ref(idx) => self.resolve_ref(idx),
        }
    }

    /// 他参照の変数を所有するスクリプト (SCPT) を解決する。
    /// 付着スクリプト (`attached_scripts`) → クエスト付属スクリプトの順。
    fn owner_script_id(&self, owner: FormId) -> Option<FormId> {
        if let Some(&sid) = self.vm.attached_scripts.get(&owner) {
            return Some(sid);
        }
        self.vm
            .quest_manager
            .quests
            .get(&owner)
            .and_then(|q| q.script_form_id)
    }

    fn read_var(&mut self, owner: Option<FormId>, var: VarOperand) -> Value {
        match owner {
            Some(f) if Some(f) == self.ctx.self_ref => self.instance.get(var.index),
            Some(f) => {
                // 原典では変数ストアはスクリプトインスタンスごとに 1 つ
                // であり、`OtherREF.var` の読みは相手インスタンスの実
                // ストアから読む。解決できない参照だけが互換ストア
                // (`scda_vars`) へ落ちる。
                // 実データの裏付け: SCPT 0x00038E9E (CG02DadSCRIPT) の
                // OnPackageDone が `set CG02.DadReady to 1` とクエスト
                // 変数を書き、クエストスクリプト本体がそれを読む。
                if let Some(sid) = self.owner_script_id(f) {
                    if let Some(inst) = self.vm.scda_instances.get(&(sid, f)) {
                        return inst.get(var.index);
                    }
                }
                self.vm
                    .scda_vars
                    .get(&(f, var.index))
                    .cloned()
                    .unwrap_or_default()
            }
            None => self.instance.get(var.index),
        }
    }

    fn write_var(&mut self, owner: Option<FormId>, var: VarOperand, value: Value) {
        match owner {
            Some(f) if Some(f) == self.ctx.self_ref => self.instance.set(var.index, value),
            Some(f) => {
                // 読み側と同じ原則: 相手インスタンスの実ストアへ書く
                // (read_var のコメント参照)。旧実装は互換ストア
                // `scda_vars` へ書くのみで、相手の GameMode が読む
                // インスタンスには永遠に届かなかった。
                if let Some(sid) = self.owner_script_id(f) {
                    let var_count = self
                        .vm
                        .scripts
                        .get(&sid)
                        .map(|r| r.local_vars.len())
                        .unwrap_or(0);
                    let inst = self
                        .vm
                        .scda_instances
                        .entry((sid, f))
                        .or_insert_with(|| ScriptInstance::new(var_count));
                    inst.set(var.index, value);
                    return;
                }
                self.vm.scda_vars.insert((f, var.index), value);
            }
            None => self.instance.set(var.index, value),
        }
    }

    fn eval_operand(&mut self, operand: &Operand) -> Value {
        match operand {
            Operand::Ref(idx) => match self.resolve_ref(*idx) {
                Some(f) => Value::Ref(f),
                None => Value::Ref(FormId(0)),
            },
            Operand::RefVar(idx, var) => {
                let owner = self.resolve_ref(*idx);
                self.read_var(owner, *var)
            }
            Operand::Var(var) => self.instance.get(var.index),
            Operand::Global(idx) => {
                let form = self.resolve_ref(*idx);
                match form {
                    Some(f) => Value::Num(self.vm.globals_by_id.get(&f).copied().unwrap_or(0.0)),
                    None => Value::Num(0.0),
                }
            }
            Operand::FormValue(idx) => match self.resolve_ref(*idx) {
                Some(f) => Value::Ref(f),
                None => Value::Ref(FormId(0)),
            },
            Operand::Int(n) => Value::Num(*n as f64),
            Operand::Float(x) => Value::Num(*x),
            Operand::Str(s) => Value::Str(s.clone()),
            Operand::Axis(b) => Value::Num(*b as f64),
            Operand::RawU16(n) => Value::Num(*n as f64),
            Operand::Call(call) => self.eval_call(call),
        }
    }

    fn assign(&mut self, subject: Subject, target: &Operand, value: Value) {
        match (subject, target) {
            (Subject::Ref(idx), Operand::Var(var)) => {
                let owner = self.resolve_ref(idx);
                self.write_var(owner, *var, value);
            }
            (_, Operand::Var(var)) => {
                let v = *var;
                self.instance.set(v.index, value);
            }
            (_, Operand::RefVar(idx, var)) => {
                let owner = self.resolve_ref(*idx);
                self.write_var(owner, *var, value);
            }
            (_, Operand::Global(idx)) => {
                if let Some(f) = self.resolve_ref(*idx) {
                    self.vm.globals_by_id.insert(f, value.as_num());
                }
            }
            _ => {
                self.report.unresolved_operands += 1;
            }
        }
    }

    fn eval_expr(&mut self, expr: &Expr) -> Value {
        let mut stack: Vec<Value> = Vec::new();
        for token in &expr.tokens {
            match token {
                ExprToken::Push(op) => {
                    let v = self.eval_operand(op);
                    stack.push(v);
                }
                ExprToken::Call(call) => {
                    let v = self.eval_call(call);
                    stack.push(v);
                }
                ExprToken::Op(kind) => apply_op(&mut stack, *kind),
            }
        }
        stack.pop().unwrap_or_default()
    }

    fn eval_call(&mut self, call: &CallExpr) -> Value {
        let subject = match &call.subject {
            Some(op) => match self.eval_operand(op) {
                Value::Ref(f) => Some(f),
                _ => None,
            },
            None => self.ctx.self_ref,
        };
        let args: Vec<Value> = call.args.iter().map(|a| self.eval_operand(a)).collect();
        self.dispatch(subject, call.function, &args, call.special, call.display_time)
    }

    /// Execute a flat statement list with the original's
    /// program-counter + branch-chain model.
    fn exec_stmts(&mut self, stmts: &[Stmt]) {
        let mut pc = 0usize;
        let mut chain: Vec<bool> = Vec::new();
        while pc < stmts.len() {
            if self.report.returned {
                return;
            }
            self.report.statements_executed += 1;
            match &stmts[pc] {
                Stmt::Set { subject, target, expr } => {
                    let value = self.eval_expr(expr);
                    self.assign(*subject, target, value);
                    pc += 1;
                }
                Stmt::If { cond, skip } => {
                    let taken = self.eval_expr(cond).truthy();
                    chain.push(taken);
                    if taken {
                        pc += 1;
                    } else {
                        pc += 1 + *skip as usize;
                    }
                }
                Stmt::ElseIf { cond, skip } => {
                    if chain.is_empty() {
                        chain.push(false);
                    }
                    let top = *chain.last().unwrap();
                    if top {
                        pc += 1 + *skip as usize;
                    } else if self.eval_expr(cond).truthy() {
                        *chain.last_mut().unwrap() = true;
                        pc += 1;
                    } else {
                        pc += 1 + *skip as usize;
                    }
                }
                Stmt::Else { skip } => {
                    if chain.is_empty() {
                        chain.push(false);
                    }
                    let top = *chain.last().unwrap();
                    if top {
                        pc += 1 + *skip as usize;
                    } else {
                        *chain.last_mut().unwrap() = true;
                        pc += 1;
                    }
                }
                Stmt::EndIf => {
                    chain.pop();
                    pc += 1;
                }
                Stmt::Call(call) => {
                    let subject = self.subject_form(call.subject);
                    let args: Vec<Value> =
                        call.args.iter().map(|a| self.eval_operand(a)).collect();
                    self.dispatch(subject, call.function, &args, call.special, call.display_time);
                    pc += 1;
                }
                Stmt::Return => {
                    self.report.returned = true;
                    return;
                }
            }
        }
    }

    fn seam(&mut self, function: u16, subject: Option<FormId>, reason: &'static str) -> Value {
        let name = function_spec(function).map(|s| s.name).unwrap_or("");
        self.report.seam_calls.push(SeamCall { function, name, subject, reason });
        Value::Num(0.0)
    }

    /// Function dispatch. Every index in the table lands in exactly
    /// one arm: a modelled effect, or an explicit seam record.
    fn dispatch(
        &mut self,
        subject: Option<FormId>,
        function: u16,
        args: &[Value],
        _special: SpecialForm,
        _display_time: f32,
    ) -> Value {
        if function_spec(function).is_none() {
            self.report.unknown_functions.push(function);
            return Value::Num(0.0);
        }
        let arg = |i: usize| args.get(i).cloned().unwrap_or_default();
        let argf = |i: usize| arg(i).as_num();
        let argform = |i: usize| -> Option<FormId> {
            match args.get(i) {
                Some(Value::Ref(f)) => Some(*f),
                Some(Value::Num(n)) if *n != 0.0 => Some(FormId(*n as u32)),
                _ => None,
            }
        };
        // Quest resolution for quest functions: an explicit quest
        // operand wins, then the call subject, then the script self.
        let quest_of = |this: &Self| -> Option<FormId> {
            argform(0).or(subject).or(this.ctx.self_ref)
        };
        let modelled = |this: &mut Self| this.report.modelled_calls += 1;

        match function {
            // --- quest state (QuestManager) ---
            57 => {
                // SetStage [stage] (quest = subject/self or arg)
                let (quest, stage) = if args.len() >= 2 {
                    (argform(0), argf(1))
                } else {
                    (subject.or(self.ctx.self_ref), argf(0))
                };
                if let Some(q) = quest {
                    // The stage item's log entries ALL execute in
                    // the original (FUN_0055e8a0 iterates them);
                    // queue each entry as its own pending item so
                    // no entry is dropped (F-15).
                    for result in self.vm.quest_manager.set_stage(q, stage as u16, None) {
                        // Deferred to the next frame's GameMode loop,
                        // exactly as the original defers stage result
                        // scripts; NOT executed inline here.
                        self.vm.pending_stage_scripts.push_back((q, stage as u16, result));
                    }
                    // S-CG01DAD-4: the mirror must hold the manager's
                    // post-update stage (canon FUN_0055c9c0 keeps the
                    // stage monotonic: max(current, specified)), never
                    // the raw requested value.
                    let current = self.vm.quest_manager.get_stage(q) as u32;
                    self.vm.quest_stages.insert(q, current);
                }
                modelled(self);
                Value::Num(0.0)
            }
            67 => {
                // GetInCell [cell] (FUN_005100c0): 主語の所属セル
                // 記録と引数セルの名前前方一致。VM が所属セル記録
                // ("{:08X}.cell") を保持するため CTDA 評価と同じ
                // 規則で判定できる (F-17: 従来はシームで常時 0 を
                // 返し、CG04Script の脱出ゲートが誤発火していた)。
                let subj = subject.or(self.ctx.self_ref);
                let result = match (subj, argform(0)) {
                    (Some(s), Some(arg_cell)) => self.vm.get_in_cell(s, arg_cell),
                    _ => false,
                };
                modelled(self);
                Value::Num(result as i32 as f64)
            }
            84 => {
                // GetDeadCount [base]: ベース FormID 単位の死亡数。
                // VM が OnDeath イベント処理で加算する台帳を読む
                // (F-22: 従来はシームで常時 0 を返し、CG04 の
                // ローチ全滅ステージ 30 が発火しなかった)。
                let result = argform(0).map(|b| self.vm.dead_count(b)).unwrap_or(0);
                modelled(self);
                Value::Num(result as f64)
            }
            157 => {
                // GetOpenState: ドア / コンテナの開閉状態。
                // テキスト経路と共通の locals キー保持を読む
                // (F-23: 従来はシームで常時 0 を返し、CG04Script
                // のギアドア開放ゲート 142→144 が発火しなかった)。
                let target = subject.or(self.ctx.self_ref);
                let result = target.map(|t| self.vm.get_open_state(t)).unwrap_or(3);
                modelled(self);
                Value::Num(result as f64)
            }
            221 => {
                // SetOpenState [state]: 開閉状態を共通保持へ書く
                // (F-23)。
                if let Some(t) = subject.or(self.ctx.self_ref) {
                    self.vm.set_open_state(t, argf(0) as u32);
                }
                modelled(self);
                Value::Num(0.0)
            }
            363 => {
                // GetLinkedRef: XLKR のリンク先参照 (F-23)。
                // セルセットアップ時に VM へ登録された表を読む。
                let target = subject.or(self.ctx.self_ref);
                let result = target.and_then(|t| self.vm.linked_refs.get(&t).copied());
                modelled(self);
                match result {
                    Some(f) => Value::Ref(f),
                    None => Value::Num(0.0),
                }
            }
            13 => {
                // Activate [actionRef]: 対象の有効化をエンジンへ
                // 要求する (F-23: 従来はシームで、ポッドの
                // GameMode からのギアドア有効化が消えていた)。
                // 消化はエンジンの毎フレーム処理
                // (process_activation_requests) が行う。
                // ただし OnActivate ディスパッチ中の対象自身への
                // Activate は「既定動作の要求」であり、キューの
                // 往復にせずディスパッチャの seam 検出
                // (trigger_default_activate) へ渡す (ギアドアの
                // VaultDoorSCRIPT の原典パターン)。
                if let Some(t) = subject.or(self.ctx.self_ref) {
                    if self.vm.activate_dispatch_target == Some(t) {
                        return self.seam(
                            13,
                            Some(t),
                            "self-Activate during OnActivate dispatch (default activation requested)",
                        );
                    }
                    self.vm.activation_requests.push((t, argform(0)));
                }
                modelled(self);
                Value::Num(0.0)
            }
            58 => {
                // GetStage
                let q = quest_of(self);
                modelled(self);
                Value::Num(q.map(|q| self.vm.get_stage(q) as f64).unwrap_or(0.0))
            }
            59 => {
                // GetStageDone [quest] stage | stage
                let (quest, stage) = if args.len() >= 2 {
                    (argform(0), argf(1))
                } else {
                    (subject.or(self.ctx.self_ref), argf(0))
                };
                modelled(self);
                Value::Num(match quest {
                    Some(q) => self.vm.quest_manager.get_stage_done(q, stage as u16) as i32 as f64,
                    None => 0.0,
                })
            }
            113 => {
                // CompleteQuest
                if let Some(q) = quest_of(self) {
                    self.vm.quest_manager.complete_quest(q);
                }
                modelled(self);
                Value::Num(0.0)
            }
            54 => {
                // StartQuest — 参照元: 原典 FUN_00525000 →
                // TESQuest::SetEnabled (FUN_0055c690) を真で呼ぶ。
                // ステージには触れない。
                if let Some(q) = quest_of(self) {
                    self.vm.quest_manager.set_quest_enabled(q, true);
                }
                modelled(self);
                Value::Num(0.0)
            }
            55 => {
                // StopQuest — 参照元: 原典 FUN_00525050 →
                // TESQuest::SetEnabled (FUN_0055c690) を偽で呼ぶ。
                // CompleteQuest とは別コマンドで、完了ビットは立てない。
                if let Some(q) = quest_of(self) {
                    self.vm.quest_manager.set_quest_enabled(q, false);
                }
                modelled(self);
                Value::Num(0.0)
            }
            56 => {
                // GetQuestRunning — 参照元: 原典 FUN_0050fbe0 —
                // TESQuest +0x3C bit0 (有効) をそのまま返す。
                let q = quest_of(self);
                modelled(self);
                Value::Num(match q {
                    Some(q) => self.vm.quest_manager.is_quest_running(q) as i32 as f64,
                    None => 0.0,
                })
            }
            546 => {
                // GetQuestCompleted — 参照元: 原典 FUN_0050fc30 —
                // TESQuest +0x3C bit1 (完了) をそのまま返す。
                let q = quest_of(self);
                modelled(self);
                Value::Num(match q {
                    Some(q) => self.vm.quest_manager.is_quest_completed(q) as i32 as f64,
                    None => 0.0,
                })
            }
            420 => {
                // GetObjectiveCompleted [quest] objective — 参照元: 原典 FUN_0052dce0。
                // 引数形は設定側 418 と同一 (quest ref, objective)。
                let (quest, objective) = if args.len() >= 2 {
                    (argform(0), argf(1) as u32)
                } else {
                    (quest_of(self), argf(0) as u32)
                };
                modelled(self);
                Value::Num(match quest {
                    Some(q) => {
                        self.vm.quest_manager.is_objective_completed(q, objective) as i32 as f64
                    }
                    None => 0.0,
                })
            }
            421 => {
                // GetObjectiveDisplayed [quest] objective — 参照元: 原典 FUN_0052dd90。
                // 引数形は設定側 419 と同一 (quest ref, objective)。
                let (quest, objective) = if args.len() >= 2 {
                    (argform(0), argf(1) as u32)
                } else {
                    (quest_of(self), argf(0) as u32)
                };
                modelled(self);
                Value::Num(match quest {
                    Some(q) => {
                        self.vm.quest_manager.is_objective_displayed(q, objective) as i32 as f64
                    }
                    None => 0.0,
                })
            }
            418 => {
                // SetObjectiveCompleted [quest] objective flag
                // 実バイトコードで確認した引数形 (SCPT 0x0005AE60 の実 SCDA):
                // (quest ref, objective, flag) の 3 引数。対象外の旧実装は
                // argf(0) (= クエスト FormID の数値) を目標番号と誤読していた。
                let (quest, objective, flag) = if args.len() >= 3 {
                    (argform(0), argf(1) as u32, argf(2) != 0.0)
                } else {
                    (quest_of(self), argf(0) as u32, argf(1) != 0.0)
                };
                if let Some(q) = quest {
                    self.vm.quest_manager.set_objective_completed(q, objective, flag);
                }
                modelled(self);
                Value::Num(0.0)
            }
            419 => {
                // SetObjectiveDisplayed [quest] objective flag
                // 引数形は 418 と同一 (実 SCDA で確認済み)。
                let (quest, objective, flag) = if args.len() >= 3 {
                    (argform(0), argf(1) as u32, argf(2) != 0.0)
                } else {
                    (quest_of(self), argf(0) as u32, argf(1) != 0.0)
                };
                if let Some(q) = quest {
                    self.vm.quest_manager.set_objective_displayed(q, objective, flag);
                }
                modelled(self);
                Value::Num(0.0)
            }
            429 => {
                // CompleteAllObjectives
                if let Some(q) = quest_of(self) {
                    self.vm.quest_manager.complete_all_objectives(q);
                }
                modelled(self);
                Value::Num(0.0)
            }
            475 => {
                // ResetQuest
                if let Some(q) = quest_of(self) {
                    self.vm.quest_manager.reset_quest(q);
                }
                modelled(self);
                Value::Num(0.0)
            }
            476 => {
                // SetQuestDelay delay
                if let Some(q) = quest_of(self) {
                    self.vm.quest_manager.set_quest_delay(q, argf(0) as f32);
                }
                modelled(self);
                Value::Num(0.0)
            }
            88 => {
                // AddTopic topic
                if let Some(t) = argform(0) {
                    self.vm.quest_manager.add_topic(&format!("{:08X}", t.0));
                }
                modelled(self);
                Value::Num(0.0)
            }
            // --- inventory (player + per-reference container_inventories) ---
            2 | 82 | 47 => {
                let target = subject.unwrap_or(PLAYER);
                let item = argform(0).unwrap_or(FormId(0));
                modelled(self);
                if target == PLAYER {
                    match function {
                        2 => {
                            self.vm.add_item(item, argf(1).max(0.0) as u32);
                            Value::Num(0.0)
                        }
                        82 => {
                            let removed = self.vm.remove_item(item, argf(1).max(0.0) as u32);
                            Value::Num(removed as f64)
                        }
                        _ => Value::Num(self.vm.get_item_count(item) as f64),
                    }
                } else {
                    let inv = self.vm.container_inventories.entry(target.0).or_default();
                    match function {
                        2 => {
                            let count = argf(1).max(1.0) as u32;
                            if let Some(entry) = inv.iter_mut().find(|(id, _, _)| *id == item) {
                                entry.1 = entry.1.saturating_add(count);
                            } else {
                                inv.push((item, count, format!("{:08X}", item.0)));
                            }
                            Value::Num(0.0)
                        }
                        82 => {
                            let req = argf(1).max(0.0) as u32;
                            let mut removed = 0u32;
                            if let Some(pos) = inv.iter().position(|(id, _, _)| *id == item) {
                                let take = inv[pos].1.min(req);
                                inv[pos].1 -= take;
                                removed = take;
                                if inv[pos].1 == 0 {
                                    inv.remove(pos);
                                }
                            }
                            Value::Num(removed as f64)
                        }
                        _ => {
                            let count: u32 = inv
                                .iter()
                                .filter(|(id, _, _)| *id == item)
                                .map(|(_, c, _)| *c)
                                .sum();
                            Value::Num(count as f64)
                        }
                    }
                }
            }
            173 => {
                // RemoveAllItems [targetContainer, retainOwnership]
                let target = subject.unwrap_or(PLAYER);
                let dest = argform(0);
                modelled(self);
                if target == PLAYER {
                    let drained: Vec<(FormId, u32)> = self.vm.inventory.drain().collect();
                    self.vm
                        .world_state
                        .pending_player_inventory_ops
                        .push(crate::world_state::PlayerInventoryOp::Clear);
                    if let Some(d) = dest {
                        if d == PLAYER {
                            for (id, c) in drained {
                                self.vm.add_item(id, c);
                            }
                        } else {
                            let inv = self.vm.container_inventories.entry(d.0).or_default();
                            for (id, c) in drained {
                                inv.push((id, c, format!("{:08X}", id.0)));
                            }
                        }
                    }
                } else if let Some(drained) = self.vm.container_inventories.remove(&target.0) {
                    if let Some(d) = dest {
                        if d == PLAYER {
                            for (id, c, _) in drained {
                                self.vm.add_item(id, c);
                            }
                        } else {
                            self.vm
                                .container_inventories
                                .entry(d.0)
                                .or_default()
                                .extend(drained);
                        }
                    }
                }
                Value::Num(0.0)
            }
            // --- object state ---
            33 => {
                if let Some(s) = subject {
                    self.vm.disabled_objects.remove(&s);
                    self.vm.enabled_objects.insert(s);
                }
                modelled(self);
                Value::Num(0.0)
            }
            34 => {
                if let Some(s) = subject {
                    self.vm.enabled_objects.remove(&s);
                    self.vm.disabled_objects.insert(s);
                }
                modelled(self);
                Value::Num(0.0)
            }
            35 => {
                // GetDisabled (FUN_GetDisabled = 35、opcodes.rs
                // FN_GET_DISABLED): 参照の実効無効状態を返す
                // (XESP 連鎖込みの導出は ScriptVm::effective_disabled、
                // テキスト経路 functions::state の getdisabled と
                // 同じ意味論)。以前は seam 分類 ("query against
                // game state not held by ScriptVm") で常に 0 を
                // 返していたが、状態そのものは Enable (33) /
                // Disable (34) が読み書きする disabled_objects に
                // 保持されており、分類が古かった。常駐配置の
                // 初期無効 (RadioEnclaveREF 等) を種付けしても
                // クエストスクリプトから見えない一因だった。
                let target = subject.or(self.ctx.self_ref);
                modelled(self);
                Value::Num(match target {
                    Some(t) => self.vm.effective_disabled(t) as i32 as f64,
                    None => 0.0,
                })
            }
            // --- マップマーカー / ターミナル (S-TP-1 / S-TP-2) ---
            // ShowMap (85): 第 1 引数 = マーカー配置参照。末尾フラグは
            // 出荷データでは 0 しか現れない (TERM 000CB4D7 項目の
            // バイトコード実測: args = [Ref(マーカー), Int(0)]) ため
            // 受け取るだけにする。
            85 => {
                if let Some(m) = argform(0) {
                    self.vm.show_map_marker(m);
                }
                modelled(self);
                Value::Num(0.0)
            }
            // ForceTerminalBack (547): 引数なし (同 TERM 項目の
            // バイトコード実測)。VM の要求カウンタを進め、ターミナル
            // 側が項目スクリプト実行直後に差分を消費する。
            547 => {
                self.vm.request_terminal_back();
                modelled(self);
                Value::Num(0.0)
            }
            114 => {
                // Lock (実行ハンドラ FUN_00527e70): 第 1 引数 = レベル。
                // レベルが 0 でない場合のみ既存レベルを上書きする。
                if let Some(s) = subject {
                    self.vm.unlocked_objects.remove(&s);
                    self.vm.apply_lock_level(s, argf(0) as i32);
                }
                modelled(self);
                Value::Num(0.0)
            }
            115 => {
                if let Some(s) = subject {
                    self.vm.unlock(s);
                }
                modelled(self);
                Value::Num(0.0)
            }
            // --- actor values (index-keyed store) ---
            14 | 15 | 16 | 385 | 386 => {
                let target = subject.unwrap_or(PLAYER);
                let av = argf(0) as u16;
                let cur = self
                    .vm
                    .actor_values_by_index
                    .get(&target)
                    .and_then(|m| m.get(&av))
                    .copied()
                    .unwrap_or_else(|| unset_actor_value_default(av));
                modelled(self);
                match function {
                    14 => Value::Num(cur),
                    f => {
                        let v = match f {
                            15 => argf(1),
                            385 => cur - argf(1),
                            _ => cur + argf(1),
                        };
                        self.vm
                            .actor_values_by_index
                            .entry(target)
                            .or_default()
                            .insert(av, v);
                        Value::Num(0.0)
                    }
                }
            }
            // GetHealthPercentage (431) / GetFatiguePercentage (128)。
            // 正典: 431 のハンドラ FUN_005221a0 → worker FUN_0050f190 は
            // アクターの FUN_006f65e0() (現在/最大体力の割合) を返し、
            // 128 のハンドラ FUN_00522180 → worker FUN_0050f130 は
            // FUN_006f6590() (疲労の割合) を返す。どちらも生存アクター
            // では常に定義済みの割合で、無傷・無疲労なら 1.0 になる。
            // シームの既定値 0.0 は割合としては「瀕死・疲労困憊」の
            // 極端値を意味し、意味が反転する (CGTutorialSCRIPT が
            // 満タンの新生児に CGTutorialHeal を表示した原因。
            // 2026-12-16 実機撮影 evidence/2026-12-16 で確認)。
            // 本 VM の疎ストアでは対象 AV (Health / Fatigue) が
            // 未記録 = その AV への記録済みの変化が無い = 満タン
            // (1.0) として扱い、記録がある場合はテキスト経路
            // (functions::stats の gethealthpercentage /
            // getfatiguepercentage) と同じ規約 (現在値 / 既定の
            // 最大 100) で割合化する。エンジン側の実体力 (戦闘状態)
            // がこのストアへ同期されていない点は残存シーム
            // (SEAMS.md S16-TUTORIAL-HEAL 参照)。
            431 | 128 => {
                let target = subject.unwrap_or(PLAYER);
                let av_name = if function == 431 { "Health" } else { "Fatigue" };
                let av = fo3_esm::actor_values::av_index_of(av_name).map(|i| i as u16);
                let cur = av
                    .and_then(|av| {
                        self.vm
                            .actor_values_by_index
                            .get(&target)
                            .and_then(|m| m.get(&av))
                            .copied()
                    })
                    .unwrap_or(100.0);
                modelled(self);
                if cur <= 0.0 {
                    Value::Num(0.0)
                } else {
                    Value::Num((cur / 100.0).min(1.0))
                }
            }
            // --- queues and requests ---
            38 => {
                if let Some(snd) = argform(0) {
                    self.vm.sound_queue.push(format!("{:08X}", snd.0));
                }
                modelled(self);
                Value::Num(0.0)
            }
            51 => {
                if let Some(topic) = argform(0) {
                    self.vm.push_say(subject, format!("{:08X}", topic.0), None);
                }
                modelled(self);
                Value::Num(0.0)
            }
            // SayTo (idx 52, 実行ハンドラ FUN_00534660): 引数 = (Actor,
            // Topic, Integer 任意, Integer 任意) で、subject が相手へ
            // トピックを話す (ParamInfo は functions/dialogue.rs の
            // テキスト経路 "sayto" と同一の正典)。Say (51) と同じく
            // トピックを say_queue へ積むのが会話エンジンへの接続点。
            // 第3・第4引数のフラグはテキスト経路と同じく未同定シーム。
            // 実データの裏付け: SCPT 0x0002C9F6 (CG00DadSCRIPT) の
            // GameMode が `SayTo player CG00DadSpeech 1` で Dad の
            // 出産シーン台詞を開始する。本アームが無いと seam に落ちて
            // 台詞が永遠に始まらなかった。
            52 => {
                if let Some(topic) = argform(1) {
                    self.vm
                        .push_say(subject, format!("{:08X}", topic.0), argform(0));
                }
                modelled(self);
                Value::Num(0.0)
            }
            89 => {
                if let Some(msg) = argform(0) {
                    let msg_hex = format!("{:08X}", msg.0);
                    if !self
                        .vm
                        .show_messages
                        .iter()
                        .any(|m| m.eq_ignore_ascii_case(&msg_hex))
                    {
                        self.vm.show_messages.push(msg_hex);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            481 => {
                // GetPlayerName: 名前入力メニュー (TextEditMenu) の表示を
                // 要求し、chargen_events へ積む。テキスト経路
                // (vm.rs の名前ディスパッチ) と同一の接続点。
                // 同定根拠: exe ScriptFunction テーブル idx 481 =
                // getplayername (scda_table.rs、引数なし・戻り値なし)。
                // 実メニュー定義は出荷データの
                // menus\dialog\texteditmenu.xml (Fallout - Misc.bsa)。
                // CG00 ステージ 40 の結果スクリプトが呼ぶ関数で、
                // 本アームが無いと seam の既定動作に落ちて名前入力が
                // 開かず、クエスト連鎖が名前入力待ちのまま止まる。
                println!("[Script] GetPlayerName: プレイヤー名入力ダイアログ要求");
                self.vm.chargen_events.push("GetPlayerName".to_string());
                modelled(self);
                Value::Num(0.0)
            }
            // SSBMP (idx 494): SPECIAL ブックメニュー
            // (SPECIALBookMenu、メニュー種別 1060) を開く。引数は
            // SPECIAL 合計の目標値。実バイトコードの裏付け:
            // CG01SpecialBookSCRIPT (0x0002ECB9) の OnActivate が
            // setstage CG01 50 の直後に `ssbmp 40` を呼ぶ。本アームが
            // 無いと seam の既定動作に落ち、CG01 ステージ 50 で本が
            // 開かずクエスト連鎖が止まる。テキスト経路 (vm.rs の
            // execute_statement) と同じイベント形式に積む。
            494 => {
                let total = argf(0) as i32;
                if total > 0 {
                    println!("[Script] SSBMP: SPECIAL ブック要求 (合計目標 {})", total);
                    self.vm.chargen_events.push(format!("ssbmp:{}", total));
                } else {
                    println!("[Script] SSBMP: SPECIAL ブック要求 (合計目標なし)");
                    self.vm.chargen_events.push("ssbmp".to_string());
                }
                modelled(self);
                Value::Num(0.0)
            }
            // SetSPECIALPoints (idx 536): CharGenMenu (メニュー種別
            // 1048) の SPECIAL ページを開く。引数は合計目標値。
            // 実スクリプト: Vault101ExitScript (0x0005CF93) の
            // GameMode が CG04VaultExitMessage のボタン 2 で
            // `SetSPECIALPoints 40` を呼ぶ。
            536 => {
                let total = argf(0) as i32;
                if total > 0 {
                    println!(
                        "[Script] SetSPECIALPoints: CharGen SPECIAL ページ要求 (合計目標 {})",
                        total
                    );
                    self.vm
                        .chargen_events
                        .push(format!("setspecialpoints:{}", total));
                } else {
                    self.vm.chargen_events.push("setspecialpoints".to_string());
                }
                modelled(self);
                Value::Num(0.0)
            }
            // AddSpecialPoints (idx 537): CharGenMenu の SPECIAL
            // ページを「追加配分」形で開く。引数は追加点数。
            // 実スクリプト: クエスト Generic (0x000038B2) の
            // ステージ 101-110 が Intense Training パークの
            // ランクごとに `AddSpecialPoints 1` を呼ぶ (結果
            // スクリプト経由でも同形式のイベントに積む)。
            537 => {
                let extra = argf(0) as i32;
                if extra > 0 {
                    println!(
                        "[Script] AddSpecialPoints: CharGen SPECIAL ページ要求 (追加 {} 点)",
                        extra
                    );
                    self.vm
                        .chargen_events
                        .push(format!("addspecialpoints:{}", extra));
                } else {
                    self.vm.chargen_events.push("addspecialpoints".to_string());
                }
                modelled(self);
                Value::Num(0.0)
            }
            // SetTagSkills (idx 538): CharGenMenu のタグページを開く。
            // 引数はタグ指定数。実スクリプト: Vault101ExitScript の
            // GameMode がボタン 3 で `SetTagSkills 3` を呼ぶ。
            538 => {
                let count = argf(0) as u32;
                if count > 0 {
                    println!("[Script] SetTagSkills: CharGen タグページ要求 ({} 個)", count);
                    self.vm
                        .chargen_events
                        .push(format!("settagskills:{}", count));
                } else {
                    self.vm.chargen_events.push("settagskills".to_string());
                }
                modelled(self);
                Value::Num(0.0)
            }
            // AddTagSkills (idx 539、本体 FUN_0052d3e0):
            // SetTagSkills と同じキャラメイク画面ワーカー
            // FUN_0061a0a0 を種別 1 で呼ぶ。保持形は idx 538 に揃える。
            539 => {
                let count = argf(0) as u32;
                if count > 0 {
                    self.vm
                        .chargen_events
                        .push(format!("addtagskills:{}", count));
                } else {
                    self.vm.chargen_events.push("addtagskills".to_string());
                }
                modelled(self);
                Value::Num(0.0)
            }
            // SetPCCanUsePowerArmor (idx 553、本体 FUN_00530440):
            // プレイヤー文脈の enabled バイトへ (引数 != 0) を書く。
            553 => {
                self.vm.pc_can_use_power_armor = argf(0) != 0.0;
                modelled(self);
                Value::Num(0.0)
            }
            // KillQuestUpdates (idx 561、本体 FUN_005305e0):
            // 大域構造 DAT_010762b4 の +0x218 バイトを true にする。
            561 => {
                self.vm.quest_updates_killed = true;
                modelled(self);
                Value::Num(0.0)
            }
            // MatchRace (idx 485): 対象 (subject) の種族を引数の
            // アクターへ合わせる。実スクリプト: CG00 ステージ 65 の
            // 結果スクリプトと Vault101ExitScript の GameMode が
            // Dad 系参照へ `MatchRace player` を呼ぶ。VM 側の記録は
            // ScriptVm::apply_match_race が担い、モデル再構築への
            // 適用はエンジン側消費者の管轄 (シーム S-GUI-4)。
            485 => {
                if let (Some(target), Some(source)) = (subject, argform(0)) {
                    if !self.vm.apply_match_race(target, source) {
                        println!(
                            "[Script] MatchRace: 複写元の種族が未解決のため記録しません (対象 {:08X})",
                            target.0
                        );
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            // MatchFaceGeometry (idx 479): 対象 (subject) の顔形状を
            // 第1引数のアクターへ、第2引数の顔テンプレートを基準に
            // 合わせる要求。実スクリプト: CG00 ステージ 65
            // `CG01DadREF.MatchFaceGeometry player CGMatchFace`。
            // 記録は ScriptVm::apply_match_face_geometry が担い、
            // 実適用は FaceGen 消費者の管轄 (シーム S-GUI-4)。
            479 => {
                if let (Some(target), Some(source), Some(template)) =
                    (subject, argform(0), argform(1))
                {
                    self.vm.apply_match_face_geometry(target, source, template);
                }
                modelled(self);
                Value::Num(0.0)
            }
            94 => {
                self.vm.evaluate_package_requests.push(subject);
                modelled(self);
                Value::Num(0.0)
            }
            151 => {
                if let Some(pkg) = argform(0) {
                    self.vm.script_package_requests.push((subject, format!("{:08X}", pkg.0)));
                }
                modelled(self);
                Value::Num(0.0)
            }
            158 => {
                if let Some(dest) = argform(0) {
                    self.vm.teleport_requests.push((subject, format!("{:08X}", dest.0)));
                }
                modelled(self);
                Value::Num(0.0)
            }
            276 => {
                if let Value::Str(name) = arg(0) {
                    self.vm.play_bink_queue.push(name);
                }
                modelled(self);
                Value::Num(0.0)
            }
            401 => {
                match arg(0) {
                    Value::Str(name) => self.vm.active_imods.push(name),
                    v => self.vm.active_imods.push(format!("{:08X}", v.as_num() as u32)),
                }
                modelled(self);
                Value::Num(0.0)
            }
            402 => {
                match arg(0) {
                    Value::Str(name) => self.vm.active_imods.retain(|m| m != &name),
                    v => {
                        let key = format!("{:08X}", v.as_num() as u32);
                        self.vm.active_imods.retain(|m| m != &key);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            19 => {
                // PlayGroup group-enum flag (enum names per Gamebryo)
                if let Some(s) = subject {
                    let g = argf(0) as u16;
                    let name = match g {
                        3 => "Forward".to_string(),
                        4 => "Backward".to_string(),
                        other => format!("Group{other}"),
                    };
                    self.vm.playgroup_queue.push((s, name));
                }
                modelled(self);
                Value::Num(0.0)
            }
            // --- player controls ---
            96 | 97 => {
                // 引数順・省略時の扱いは `ScriptVm::apply_player_controls` 参照
                // (旧対応付けは第2引数を視点、第6引数をカメラ切替としており
                // 実スクリプトの仕様と食い違っていた)。
                let enable = function == 96;
                let values: Vec<f32> = (0..args.len()).map(|i| argf(i) as f32).collect();
                self.vm.apply_player_controls(&values, enable);
                modelled(self);
                Value::Num(0.0)
            }
            // --- pure queries over engine state ---
            1 => {
                // GetDistance [TargetRef]: 正典 FUN_0051e2f0 →
                // FUN_0050eb80 → FUN_004edbf0。戻り値は
                // DAT_00dcdb90 = FLT_MAX で初期化され、両参照が
                // 比較可能な空間に位置する場合にだけ実距離になる。
                // 位置の無い (未ロードの) 参照との距離は FLT_MAX で
                // あって 0 ではない。座標プロバイダと意味論は
                // テキスト経路と共有する
                // (functions::movement::distance_between_refs)。
                // 主語・対象が解決できない場合は原典 FUN_0050eb80 が
                // 結果を書かない (= 距離不明) ため、同じく FLT_MAX。
                // 本アームが無いと seam の既定値 0.0 が返り、
                // `player.getDistance xMS02BattleCenter < 3500` が
                // どこにいても成立して MS02QuestScript が毎フレーム
                // SayTo を積んでいた (MS02Battle スパムの根本原因)。
                let target_ref = argform(0);
                modelled(self);
                match (subject.or(self.ctx.self_ref), target_ref) {
                    (Some(me), Some(other)) => Value::Num(
                        crate::functions::movement::distance_between_refs(
                            &self.vm, me, other,
                        ) as f64,
                    ),
                    _ => Value::Num(f32::MAX as f64),
                }
            }
            12 => {
                modelled(self);
                Value::Num(self.vm.delta_time as f64)
            }
            31 => {
                // GetButtonPressed: 表示中メッセージのボタン押下番号を
                // 返し、未押下なら -1 (GECK Wiki `GetButtonPressed`、
                // テキスト経路 control.rs / vm.rs と同一の正典)。
                // 同定根拠: SCPT 0x0003A17C (CG00SCRIPT) の実 SCDA で、
                // SCTX の `set button to GetButtonPressed` に対応する
                // 式内呼び出しは idx 31 のみ (Step 13B センサス)。
                // 本アームが無いと seam の既定値 0.0 が返り、スクリプトは
                // 「ボタン 0 が押された」と誤読する (CG00 で性別選択が
                // 出現せず自動で男性になっていた原因)。
                modelled(self);
                Value::Num(self.vm.last_button_pressed.take().unwrap_or(-1) as f64)
            }
            70 | 131 => {
                // GetIsSex / GetPCIsSex: 0 = male, 1 = female.
                if function == 131 || subject.is_none() || subject == Some(PLAYER) {
                    modelled(self);
                    let want_female = argf(0) != 0.0;
                    Value::Num((want_female == self.vm.player_is_female) as i32 as f64)
                } else {
                    self.seam(function, subject, "non-player actor sex not held by ScriptVm")
                }
            }
            487 => {
                // SexChange [0=male / 1=female] [chargen フラグ]:
                // プレイヤーの性別を変更する (GECK Wiki `SexChange`)。
                // 実データ裏付け: SCPT 0x0003A17C (CG00SCRIPT) の実 SCDA
                // では `player.sexChange male 1` が args [RawU16(0), Int(1)]、
                // `player.sexChange female 1` が [RawU16(1), Int(1)]。
                // 効果先は GetIsSex / GetPCIsSex (idx 70 / 131) と INFO
                // 条件 GetIsSex が読む vm.player_is_female そのもの。
                // 第 2 引数 (chargen 中の見た目再構築フラグ) の提示側効果は
                // キャラメイク描画側の責務で、VM 状態には現れない。
                self.vm.player_is_female = argf(0) != 0.0;
                modelled(self);
                Value::Num(0.0)
            }
            105 => {
                // IsActionRef [ref]
                let probe = argform(0).or(subject);
                modelled(self);
                Value::Num((probe.is_some() && probe == self.ctx.action_ref) as i32 as f64)
            }
            205 => {
                modelled(self);
                match self.ctx.action_ref {
                    Some(f) => Value::Ref(f),
                    None => Value::Num(0.0),
                }
            }
            206 => {
                modelled(self);
                match subject.or(self.ctx.self_ref) {
                    Some(f) => Value::Ref(f),
                    None => Value::Num(0.0),
                }
            }
            // --- script coverage expansion (S-TP / S-CG01DAD) ---
            // Text-path counterparts live in functions/coverage.rs,
            // functions/worldcmds.rs and functions/requests.rs; the
            // semantics are shared (canon citations there and in the
            // ScriptVm field docs). All arms are lenient: a missing
            // subject or argument is a no-op, exactly like a failed
            // parameter extraction in the original.
            37 => {
                // PlaceAtMe (FUN_0053ca20): returns the created ref.
                let created = match (subject.or(self.ctx.self_ref), argform(0)) {
                    (Some(s), Some(base)) => {
                        let count = if args.len() > 1 { argf(1) } else { 1.0 };
                        let distance = if args.len() > 2 { argf(2) } else { 0.0 };
                        let direction = if args.len() > 3 { argf(3) } else { 0.0 };
                        Some(self.vm.place_at_me(
                            s,
                            base,
                            if count < 1.0 { 1 } else { count as u32 },
                            distance as i32,
                            direction as i32,
                        ))
                    }
                    _ => None,
                };
                modelled(self);
                match created {
                    Some(id) => Value::Ref(id),
                    None => Value::Num(0.0),
                }
            }
            465 => {
                // PlaceLeveledActorAtMe (FUN_0052ec90).
                let created = match (subject.or(self.ctx.self_ref), argform(0)) {
                    (Some(s), Some(base)) => Some(self.vm.place_leveled_actor_at_me(
                        s,
                        base,
                        if args.len() > 1 { argf(1) as i32 } else { 0 },
                        argform(2),
                    )),
                    _ => None,
                };
                modelled(self);
                match created {
                    Some(id) => Value::Ref(id),
                    None => Value::Num(0.0),
                }
            }
            95 => {
                // SendAssaultAlarm (FUN_0052f120).
                if let Some(reporter) = subject.or(self.ctx.self_ref) {
                    let assaulter = argform(0).filter(|a| *a != FormId(0x14));
                    self.vm.record_assault_alarm(crate::vm::AssaultAlarmEvent {
                        reporter,
                        assaulter,
                        faction: argform(1),
                    });
                }
                modelled(self);
                Value::Num(0.0)
            }
            257 => {
                // StopCombatAlarmOnActor (FUN_00523220).
                if let Some(a) = subject.or(self.ctx.self_ref) {
                    self.vm.request_combat_alarm_stop(a);
                }
                modelled(self);
                Value::Num(0.0)
            }
            171 => {
                // IgnoreCrime (FUN_0052fa80).
                if let Some(a) = subject.or(self.ctx.self_ref) {
                    self.vm.set_ignore_crime(a, argf(0) > 0.0);
                }
                modelled(self);
                Value::Num(0.0)
            }
            177 => {
                // SetCombatStyle (FUN_00528de0).
                if let Some(a) = subject.or(self.ctx.self_ref) {
                    self.vm.set_combat_style(a, argform(0));
                }
                modelled(self);
                Value::Num(0.0)
            }
            178 => {
                // PlaySound3D (FUN_00523640).
                if let (Some(src), Some(sound)) = (subject.or(self.ctx.self_ref), argform(0)) {
                    self.vm.sound3d_queue.push((sound, src));
                }
                modelled(self);
                Value::Num(0.0)
            }
            183 => {
                // Wait (FUN_005290c0).
                if let (Some(a), Some(p)) = (subject.or(self.ctx.self_ref), argform(0)) {
                    self.vm.request_wait(a, p);
                }
                modelled(self);
                Value::Num(0.0)
            }
            184 => {
                // StopWaiting (FUN_005291d0).
                if let (Some(a), Some(p)) = (subject.or(self.ctx.self_ref), argform(0)) {
                    self.vm.request_stop_waiting(a, p);
                }
                modelled(self);
                Value::Num(0.0)
            }
            185 => {
                // IsSwimming (FUN_00511e90): engine-fed locals mirror
                // of the process swimming byte (text path shares it).
                let v = subject
                    .or(self.ctx.self_ref)
                    .and_then(|a| {
                        self.vm
                            .locals
                            .get(&format!("{:08X}.isswimming", a.0))
                            .copied()
                    })
                    .unwrap_or(0.0);
                modelled(self);
                Value::Num(v as f64)
            }
            187 => {
                // SetCellPublicFlag (FUN_00525470).
                if args.len() >= 2 {
                    if let Some(cell) = argform(0) {
                        self.vm.cell_public_flags.insert(cell, argf(1) > 0.0);
                    }
                } else if let Some(cell) = subject.or(self.ctx.self_ref) {
                    self.vm.cell_public_flags.insert(cell, argf(0) > 0.0);
                }
                modelled(self);
                Value::Num(0.0)
            }
            189 => {
                // SetPCSleepHours (FUN_00529380).
                self.vm.pc_sleep_hours = Some(argf(0) as i32);
                modelled(self);
                Value::Num(0.0)
            }
            190 => {
                // GetAmountSoldStolen (FUN_00511f00).
                modelled(self);
                Value::Num(self.vm.amount_sold_stolen as f64)
            }
            193 | 195 | 197 | 199 => {
                // GetPCExpelled / GetPCFactionMurder /
                // GetPCEnemyofFaction / GetPCFactionAttack.
                let mask = match function {
                    193 => crate::coverage_state::PC_FACTION_EXPELLED,
                    195 => crate::coverage_state::PC_FACTION_MURDER,
                    197 => crate::coverage_state::PC_FACTION_ENEMY,
                    _ => crate::coverage_state::PC_FACTION_ATTACK,
                };
                let faction = argform(0).or_else(|| {
                    subject
                        .or(self.ctx.self_ref)
                        .filter(|s| *s != FormId(0x14))
                });
                let v = match faction {
                    Some(f) if self.vm.pc_faction_flag(f, mask) => 1.0,
                    _ => 0.0,
                };
                modelled(self);
                Value::Num(v)
            }
            194 | 196 | 198 | 200 => {
                // SetPCExpelled (FUN_005294b0) / SetPCFactionMurder
                // (FUN_005295a0) / SetPCEnemyofFaction (FUN_00529680)
                // / SetPCFactionAttack (FUN_00529760): all funnel into
                // the shared setter FUN_005512f0(mask, bool).
                let mask = match function {
                    194 => crate::coverage_state::PC_FACTION_EXPELLED,
                    196 => crate::coverage_state::PC_FACTION_MURDER,
                    198 => crate::coverage_state::PC_FACTION_ENEMY,
                    _ => crate::coverage_state::PC_FACTION_ATTACK,
                };
                if args.len() >= 2 {
                    if let Some(f) = argform(0) {
                        self.vm.set_pc_faction_flag(f, mask, argf(1) != 0.0);
                    }
                } else if args.len() == 1 {
                    if let Some(f) = subject
                        .or(self.ctx.self_ref)
                        .filter(|s| *s != FormId(0x14))
                    {
                        self.vm.set_pc_faction_flag(f, mask, argf(0) != 0.0);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            273 => {
                // EnableFastTravel (FUN_0052b030).
                self.vm.fast_travel_enabled = argf(0) != 0.0;
                modelled(self);
                Value::Num(0.0)
            }
            279 => {
                // SetOwnership (FUN_0051e640).
                if let Some(r) = subject.or(self.ctx.self_ref) {
                    self.vm
                        .set_ownership(r, argform(0).unwrap_or(FormId(0)));
                }
                modelled(self);
                Value::Num(0.0)
            }
            281 => {
                // SetCellOwnership (FUN_0052b2e0).
                if args.len() >= 2 {
                    if let Some(cell) = argform(0) {
                        self.vm
                            .set_cell_ownership(cell, argform(1).unwrap_or(FormId(0)));
                    }
                } else if let Some(cell) = subject.or(self.ctx.self_ref) {
                    self.vm
                        .set_cell_ownership(cell, argform(0).unwrap_or(FormId(0)));
                }
                modelled(self);
                Value::Num(0.0)
            }
            283 => {
                // SetCellFullName (FUN_00539c90).
                let (cell, msg) = if args.len() >= 2 {
                    (argform(0), argform(1))
                } else {
                    (subject.or(self.ctx.self_ref), argform(0))
                };
                if let (Some(cell), Some(msg)) = (cell, msg) {
                    if let Some(text) = self.vm.message_text(msg).map(|s| s.to_string()) {
                        self.vm.cell_name_overrides.insert(cell, text);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            284 => {
                // SetActorFullName (FUN_00539d20).
                if let (Some(a), Some(msg)) = (subject.or(self.ctx.self_ref), argform(0)) {
                    if let Some(text) = self.vm.message_text(msg).map(|s| s.to_string()) {
                        self.vm.actor_name_overrides.insert(a, text);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            295 => {
                // ResetInterior (FUN_0052b620).
                if let Some(cell) = argform(0).or(subject).or(self.ctx.self_ref) {
                    self.vm.interior_reset_requests.push(cell);
                }
                modelled(self);
                Value::Num(0.0)
            }
            337 => {
                // SetIgnoreFriendlyHits (FUN_0052bb90): -1 sentinel
                // and missing argument are both no-ops (S-TP-17).
                if let Some(a) = subject.or(self.ctx.self_ref) {
                    if !args.is_empty() {
                        let flag = argf(0);
                        if flag != -1.0 {
                            self.vm.locals.insert(
                                format!("{:08X}.ignorefriendlyhits", a.0),
                                if flag != 0.0 { 1.0 } else { 0.0 },
                            );
                        }
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            341 => {
                // SetItemValue (FUN_0052bc60).
                if let Some(s) = subject.or(self.ctx.self_ref) {
                    if !args.is_empty() {
                        let base = self.vm.refr_base_map.get(&s).copied().unwrap_or(s);
                        self.vm.item_value_overrides.insert(base, argf(0) as i32);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            350 => {
                // Autosave (FUN_00524230).
                self.vm.request_autosave();
                modelled(self);
                Value::Num(0.0)
            }
            369 => {
                // SetTalkingActivatorActor (FUN_0052c6b0).
                self.vm.talking_activator_actor = argform(0);
                modelled(self);
                Value::Num(0.0)
            }
            400 => {
                // PlayIdle (FUN_00534c40): the argument is the IDLE
                // editor-ID string.
                if let (Some(a), Value::Str(name)) = (subject.or(self.ctx.self_ref), arg(0)) {
                    self.vm.request_play_idle(a, &name);
                }
                modelled(self);
                Value::Num(0.0)
            }
            412 => {
                // UseWeapon (FUN_0052d950).
                if let (Some(s), Some(w)) = (subject.or(self.ctx.self_ref), argform(0)) {
                    self.vm.weapon_use_requests.push(crate::vm::WeaponUseRequest {
                        subject: s,
                        weapon: w,
                        location: argform(1).unwrap_or(FormId(0)),
                        target: argform(2).unwrap_or(FormId(0)),
                        num_attacks: if args.len() > 3 { argf(3) as i32 } else { 0 },
                        crouch_to_reload: if args.len() > 4 { argf(4) != 0.0 } else { true },
                        hold_fire: if args.len() > 5 { argf(5) != 0.0 } else { true },
                        always_hit: if args.len() > 6 { argf(6) != 0.0 } else { false },
                        do_no_damage: if args.len() > 7 { argf(7) != 0.0 } else { false },
                        target_location: argform(8).unwrap_or(FormId(0)),
                    });
                }
                modelled(self);
                Value::Num(0.0)
            }
            439 => {
                // SetMerchantContainer (FUN_0052e1f0).
                if let (Some(m), Some(c)) = (subject.or(self.ctx.self_ref), argform(0)) {
                    self.vm.merchant_containers.insert(m, c);
                }
                modelled(self);
                Value::Num(0.0)
            }
            447 | 448 => {
                // DisableNavMesh (FUN_00521370) / EnableNavMesh
                // (FUN_00521460): the string argument is the navmesh
                // FormID in hexadecimal text.
                let id = match arg(0) {
                    Value::Ref(f) => Some(f),
                    Value::Str(s) => {
                        let t = s.trim().trim_start_matches("0x").trim_start_matches("0X");
                        u32::from_str_radix(t, 16).ok().map(FormId)
                    }
                    Value::Num(n) if n != 0.0 => Some(FormId(n as u32)),
                    _ => None,
                };
                if let Some(id) = id.filter(|i| *i != FormId(0)) {
                    if function == 447 {
                        self.vm.navmesh_disabled.insert(id);
                    } else {
                        self.vm.navmesh_disabled.remove(&id);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            469 => {
                // SetBroadcastState (FUN_0052e080).
                if let Some(r) = subject.or(self.ctx.self_ref) {
                    self.vm.broadcast_states.insert(r, argf(0) > 0.0);
                }
                modelled(self);
                Value::Num(0.0)
            }
            473 => {
                // CastImmediateOnSelf (FUN_005233d0).
                if let (Some(a), Some(item)) = (subject.or(self.ctx.self_ref), argform(0)) {
                    self.vm.cast_requests.push((a, item));
                }
                modelled(self);
                Value::Num(0.0)
            }
            482 => {
                // FireWeapon (FUN_0052f2b0).
                if let (Some(s), Some(w)) = (subject.or(self.ctx.self_ref), argform(0)) {
                    self.vm.weapon_fire_requests.push((s, w));
                }
                modelled(self);
                Value::Num(0.0)
            }
            490 => {
                // SetZoneRespawns (FUN_0052f7a0).
                if args.len() >= 2 {
                    if let Some(zone) = argform(0) {
                        self.vm
                            .zone_respawn_flags
                            .insert(zone, argf(1) != 0.0);
                    }
                } else if let Some(zone) = subject.or(self.ctx.self_ref) {
                    self.vm
                        .zone_respawn_flags
                        .insert(zone, argf(0) != 0.0);
                }
                modelled(self);
                Value::Num(0.0)
            }
            493 => {
                // ResetInventory (FUN_0052f830).
                if let Some(s) = subject.or(self.ctx.self_ref) {
                    self.vm.reset_inventory_requests.push(s);
                }
                modelled(self);
                Value::Num(0.0)
            }
            508 => {
                // SetNoActivationSound (FUN_00538320).
                self.vm.no_activation_sound = argform(0);
                modelled(self);
                Value::Num(0.0)
            }
            509 => {
                // ClearNoActivationSound (FUN_0052fa30).
                self.vm.no_activation_sound = None;
                modelled(self);
                Value::Num(0.0)
            }
            512 => {
                // SetLocationSpecificLoadScreensOnly (FUN_005238c0).
                self.vm.location_specific_load_screens_only = argf(0) != 0.0;
                modelled(self);
                Value::Num(0.0)
            }
            535 => {
                // ForceSave (FUN_00524250).
                self.vm.request_force_save();
                modelled(self);
                Value::Num(0.0)
            }
            548 => {
                // PipBoyRadioOff (FUN_00530350).
                self.vm.request_pipboy_radio_off();
                modelled(self);
                Value::Num(0.0)
            }
            549 => {
                // AutoDisplayObjectives (FUN_0052a350).
                self.vm.auto_display_objectives = argf(0) > 0.0;
                modelled(self);
                Value::Num(0.0)
            }
            556 => {
                // ForceRadioStationUpdate (FUN_0052e0e0).
                self.vm.request_radio_station_update();
                modelled(self);
                Value::Num(0.0)
            }
            560 => {
                // SetLastExtDoorActivated (FUN_00530560).
                if let Some(d) = subject.or(self.ctx.self_ref) {
                    self.vm.last_ext_door_activated = Some(d);
                }
                modelled(self);
                Value::Num(0.0)
            }
            // --- 01節 M-1 是正: 位置・角度・施錠・生死・戦闘・派閥・スペル・パーク・統計 ---
            5 => {
                // GetLocked (FUN_0050f380)
                let target = subject.or(self.ctx.self_ref);
                modelled(self);
                Value::Num(target.map(|t| self.vm.locked_state(t) as f64).unwrap_or(0.0))
            }
            65 => {
                // GetLockLevel (FUN_0050f430)
                let target = subject.or(self.ctx.self_ref);
                modelled(self);
                Value::Num(
                    target
                        .and_then(|t| self.vm.lock_level_of(t))
                        .map(|l| l as f64)
                        .unwrap_or(0.0),
                )
            }
            6 | 7 => {
                // GetPos / SetPos (Axis, [val])
                let target = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                let axis = crate::world_state::VmWorldState::axis_index(argf(0));
                modelled(self);
                if function == 6 {
                    let pos = self
                        .vm
                        .world_state
                        .ref_positions
                        .get(&target)
                        .copied()
                        .unwrap_or([0.0; 3]);
                    Value::Num(pos[axis] as f64)
                } else {
                    let entry = self
                        .vm
                        .world_state
                        .ref_positions
                        .entry(target)
                        .or_insert([0.0; 3]);
                    entry[axis] = argf(1) as f32;
                    Value::Num(0.0)
                }
            }
            8 | 9 => {
                // GetAngle / SetAngle (Axis, [deg])
                let target = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                let axis = crate::world_state::VmWorldState::axis_index(argf(0));
                modelled(self);
                if function == 8 {
                    let ang = self
                        .vm
                        .world_state
                        .ref_angles
                        .get(&target)
                        .copied()
                        .unwrap_or([0.0; 3]);
                    Value::Num(ang[axis] as f64)
                } else {
                    let entry = self
                        .vm
                        .world_state
                        .ref_angles
                        .entry(target)
                        .or_insert([0.0; 3]);
                    entry[axis] = argf(1) as f32;
                    Value::Num(0.0)
                }
            }
            24 | 316 => {
                // GetScale (24) / SetScale (316)
                let target = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                modelled(self);
                if function == 24 {
                    Value::Num(
                        self.vm
                            .world_state
                            .ref_scales
                            .get(&target)
                            .copied()
                            .unwrap_or(1.0) as f64,
                    )
                } else {
                    self.vm
                        .world_state
                        .ref_scales
                        .insert(target, argf(0).clamp(0.1, 10.0) as f32);
                    Value::Num(0.0)
                }
            }
            46 => {
                // GetDead (FUN_0050f3c0)
                let target = subject.or(self.ctx.self_ref);
                modelled(self);
                let dead = target.is_some_and(|t| {
                    self.vm.world_state.dead_refs.contains(&t)
                        || self.vm.dead_counts.get(&t).copied().unwrap_or(0) > 0
                });
                Value::Num(dead as i32 as f64)
            }
            139 => {
                // Kill
                if let Some(t) = subject.or(self.ctx.self_ref) {
                    if !self.vm.world_state.essential_actors.contains(&t) {
                        self.vm.world_state.dead_refs.insert(t);
                        self.vm.world_state.kill_requests.push(t);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            140 => {
                // Resurrect
                if let Some(t) = subject.or(self.ctx.self_ref) {
                    self.vm.world_state.dead_refs.remove(&t);
                    self.vm.world_state.resurrect_requests.push(t);
                }
                modelled(self);
                Value::Num(0.0)
            }
            3 => {
                // SetEssential actor, flag
                let target = argform(0).or(subject).or(self.ctx.self_ref);
                let flag = if args.len() >= 2 { argf(1) != 0.0 } else { argf(0) != 0.0 };
                if let Some(t) = target {
                    if flag {
                        self.vm.world_state.essential_actors.insert(t);
                    } else {
                        self.vm.world_state.essential_actors.remove(&t);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            22 => {
                // StartCombat target
                let actor = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                if let Some(target) = argform(0) {
                    self.vm.world_state.combat_targets.insert(actor, target);
                }
                modelled(self);
                Value::Num(0.0)
            }
            23 => {
                // StopCombat
                let actor = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                self.vm.world_state.combat_targets.remove(&actor);
                modelled(self);
                Value::Num(0.0)
            }
            28 | 29 | 322 => {
                // AddSpell (28) / RemoveSpell (29) / Dispel (322)
                let actor = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                let spell = argform(0);
                modelled(self);
                if let Some(sp) = spell {
                    let set = self.vm.world_state.actor_spells.entry(actor).or_default();
                    let changed = if function == 28 {
                        set.insert(sp)
                    } else {
                        set.remove(&sp)
                    };
                    Value::Num(changed as i32 as f64)
                } else {
                    Value::Num(0.0)
                }
            }
            50 => {
                // GetTalkedToPC
                let target = subject.or(self.ctx.self_ref);
                modelled(self);
                Value::Num(
                    target
                        .is_some_and(|t| self.vm.world_state.talked_to_pc.contains(&t))
                        as i32 as f64,
                )
            }
            90 => {
                // SetAlert flag
                if let Some(t) = subject.or(self.ctx.self_ref) {
                    if argf(0) != 0.0 {
                        self.vm.world_state.alerted_actors.insert(t);
                    } else {
                        self.vm.world_state.alerted_actors.remove(&t);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            120 | 121 | 168 => {
                // SetEnemy (120) / SetAlly (121) / SetFactionReaction (168)
                if let (Some(f1), Some(f2)) = (argform(0), argform(1)) {
                    let val = match function {
                        120 => -100,
                        121 => 100,
                        _ => argf(2) as i32,
                    };
                    self.vm.world_state.faction_reactions.insert((f1, f2), val);
                    self.vm.world_state.faction_reactions.insert((f2, f1), val);
                }
                modelled(self);
                Value::Num(0.0)
            }
            137 | 383 | 384 => {
                // SetFactionRank (137) / AddToFaction (383) / RemoveFromFaction (384)
                let actor = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                if let Some(fac) = argform(0) {
                    if function == 384 {
                        self.vm.world_state.actor_faction_ranks.remove(&(actor, fac));
                    } else {
                        let rank = if args.len() >= 2 { argf(1) as i8 } else { 0 };
                        self.vm
                            .world_state
                            .actor_faction_ranks
                            .insert((actor, fac), rank);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            203 | 204 => {
                // GetDestroyed (203) / SetDestroyed (204)
                let target = subject.or(self.ctx.self_ref);
                modelled(self);
                if function == 203 {
                    Value::Num(
                        target.is_some_and(|t| self.vm.world_state.destroyed_refs.contains(&t))
                            as i32 as f64,
                    )
                } else {
                    if let Some(t) = target {
                        if argf(0) != 0.0 {
                            self.vm.world_state.destroyed_refs.insert(t);
                        } else {
                            self.vm.world_state.destroyed_refs.remove(&t);
                        }
                    }
                    Value::Num(0.0)
                }
            }
            211 | 236 | 241 | 243 | 443 | 453 => {
                // SetForceSneak / SetGhost / SetUnconscious / SetRestrained / MarkForDelete / SetPlayerTeammate
                if let Some(t) = subject.or(self.ctx.self_ref) {
                    let on = if function == 443 { true } else { argf(0) != 0.0 };
                    let set = match function {
                        211 => &mut self.vm.world_state.force_sneak_actors,
                        236 => &mut self.vm.world_state.ghost_actors,
                        241 => &mut self.vm.world_state.unconscious_actors,
                        243 => &mut self.vm.world_state.restrained_actors,
                        443 => &mut self.vm.world_state.marked_for_delete,
                        _ => &mut self.vm.world_state.player_teammates,
                    };
                    if on {
                        set.insert(t);
                    } else {
                        set.remove(&t);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            242 | 244 => {
                // GetUnconscious (242) / GetRestrained (244)
                let target = subject.or(self.ctx.self_ref);
                modelled(self);
                let hit = target.is_some_and(|t| {
                    if function == 242 {
                        self.vm.world_state.unconscious_actors.contains(&t)
                    } else {
                        self.vm.world_state.restrained_actors.contains(&t)
                    }
                });
                Value::Num(hit as i32 as f64)
            }
            238 | 239 => {
                // EquipItem (238) / UnequipItem (239)
                // 根拠: OpenFallout3-source FUN_0053cf40 / FUN_0053d170 —
                // 装備ストアは vm.equipped_items へ一本化し、プレイヤー対象は
                // pending_player_equip_ops でエンジンへ反映する。
                let actor = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                if let Some(item) = argform(0) {
                    if function == 238 {
                        self.vm.equip_item(actor, item);
                    } else {
                        self.vm.unequip_item(actor, item);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            311 | 312 => {
                // ModPCMiscStat (311) / GetPCMiscStat (312)
                let stat = argf(0) as u16;
                modelled(self);
                if function == 311 {
                    let delta = argf(1) as i32;
                    let entry = self.vm.world_state.misc_stats.entry(stat).or_insert(0);
                    *entry = entry.saturating_add(delta);
                    Value::Num(0.0)
                } else {
                    Value::Num(
                        self.vm
                            .world_state
                            .misc_stats
                            .get(&stat)
                            .copied()
                            .unwrap_or(0) as f64,
                    )
                }
            }
            336 => {
                // ResetHealth
                let target = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                if let Some(av) = fo3_esm::actor_values::av_index_of("Health") {
                    self.vm
                        .actor_values_by_index
                        .entry(target)
                        .or_default()
                        .insert(av as u16, 100.0);
                }
                modelled(self);
                Value::Num(0.0)
            }
            374 | 424 => {
                // AddPerk (374) / RemovePerk (424)
                let actor = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                if let Some(perk) = argform(0) {
                    let map = self.vm.world_state.actor_perks.entry(actor).or_default();
                    if function == 374 {
                        let rank = map.entry(perk).or_insert(0);
                        *rank = rank.saturating_add(1);
                    } else {
                        map.remove(&perk);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            375 => {
                // RewardXP
                let xp = argf(0).max(0.0);
                self.vm.world_state.player_xp += xp;
                modelled(self);
                Value::Num(0.0)
            }
            380 | 381 | 382 => {
                // AddNote (380) / RemoveNote (381) / GetHasNote (382)
                let note = argform(0);
                modelled(self);
                match (function, note) {
                    (380, Some(n)) => {
                        self.vm.world_state.player_notes.insert(n);
                        Value::Num(0.0)
                    }
                    (381, Some(n)) => {
                        self.vm.world_state.player_notes.remove(&n);
                        Value::Num(0.0)
                    }
                    (382, Some(n)) => {
                        Value::Num(self.vm.world_state.player_notes.contains(&n) as i32 as f64)
                    }
                    _ => Value::Num(0.0),
                }
            }
            395 => {
                // SetActorsAI flag
                if let Some(t) = subject.or(self.ctx.self_ref) {
                    if argf(0) == 0.0 {
                        self.vm.world_state.actors_ai_disabled.insert(t);
                    } else {
                        self.vm.world_state.actors_ai_disabled.remove(&t);
                    }
                }
                modelled(self);
                Value::Num(0.0)
            }
            437 => {
                // ExitGame
                self.vm.world_state.exit_game_requested = true;
                modelled(self);
                Value::Num(0.0)
            }
            516 => {
                // RewardKarma (AV 0x17 = 23)
                let delta = argf(0);
                let map = self.vm.actor_values_by_index.entry(PLAYER).or_default();
                let entry = map.entry(23).or_insert(0.0);
                *entry = (*entry + delta).clamp(-1000.0, 1000.0);
                modelled(self);
                Value::Num(0.0)
            }
            18 => {
                // GetCurrentTime (FN_GET_CURRENT_TIME = 18)
                modelled(self);
                let h = self
                    .vm
                    .globals
                    .get("GameHour")
                    .or_else(|| self.vm.globals.get("gamehour"))
                    .copied()
                    .unwrap_or(12.0) as f64;
                Value::Num(h)
            }
            36 => {
                // MenuMode (FN_MENU_MODE = 36)
                modelled(self);
                let in_menu = self.vm.pause_open
                    || self.vm.pipboy_open
                    || !self.vm.show_messages.is_empty();
                Value::Num(in_menu as i32 as f64)
            }
            71 => {
                // GetInFaction (FN_GET_IN_FACTION = 71)
                let actor = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                let in_fac = argform(0).is_some_and(|fac| {
                    self.vm
                        .world_state
                        .actor_faction_ranks
                        .get(&(actor, fac))
                        .is_some_and(|&r| r >= 0)
                });
                modelled(self);
                Value::Num(in_fac as i32 as f64)
            }
            72 | 136 => {
                // GetIsID (72) / GetIsReference (136)
                let target = subject.or(self.ctx.self_ref);
                let matched = match (target, argform(0)) {
                    (Some(a), Some(b)) => a == b,
                    _ => false,
                };
                modelled(self);
                Value::Num(matched as i32 as f64)
            }
            77 => {
                // GetRandomPercent (FN_GET_RANDOM_PERCENT = 77)
                modelled(self);
                Value::Num(crate::functions::math::canon_random_index(100) as f64)
            }
            80 => {
                // GetLevel (FN_GET_LEVEL = 80)
                let target = subject.or(self.ctx.self_ref).unwrap_or(PLAYER);
                let key = format!("{:08X}.level", target.0);
                let lvl = self.vm.locals.get(&key).copied().unwrap_or(1.0) as f64;
                modelled(self);
                Value::Num(lvl)
            }
            141 => {
                // IsTalking (FN_IS_TALKING = 141)
                modelled(self);
                Value::Num((!self.vm.say_queue.is_empty()) as i32 as f64)
            }
            // --- 拡張 SCDA 命令群 (scda_extended.rs: 名前付き 53 + クエリ 38) ---
            _ => {
                if let Some(val) = crate::scda_extended::dispatch_extended(
                    self.vm,
                    self.ctx,
                    subject,
                    function,
                    args,
                ) {
                    modelled(self);
                    val
                } else {
                    self.seam(function, subject, seam_reason(function))
                }
            }
        }
    }
}

/// Why a function's effect is a seam, grouped by the missing system.
/// (Dispatch still happens; the outcome is recorded, never silent.)
fn seam_reason(function: u16) -> &'static str {
    match function {
        22 | 23 | 120 | 121 | 139 | 140 | 168 | 394 | 395 | 491 => {
            "combat/AI state not held by ScriptVm"
        }
        3 | 90 | 92 | 93 | 124 | 126 | 137 | 141 | 159 | 165
        | 173 | 204 | 211 | 218 | 236 | 238 | 239 | 241 | 243
        | 269 | 316 | 336 | 383 | 384 | 396 | 437
        | 443 | 452 | 453 | 456 | 457 | 458 | 501 | 506 | 529 | 563 | 566 => {
            "world/actor state not held by ScriptVm"
        }
        4 | 5 | 6 | 7 | 8 | 9 | 203 | 296 => {
            "world transform/animation state not held by ScriptVm"
        }
        28 | 29 | 322 => "spell/magic state not held by ScriptVm",
        46 | 62 | 65 | 71 | 72 | 77 | 80 | 99 | 101 | 110 | 112 | 130 | 136
        | 143 | 161 | 170 | 175 | 182 | 186 | 188 | 192 | 210 | 214 | 219 | 223 | 230 | 232
        | 242 | 244 | 256 | 275 | 278 | 286 | 289 | 300 | 309 | 310 | 312 | 353 | 354 | 365
        | 367 | 368 | 372 | 392 | 398 | 399 | 409 | 438 | 446 | 449 | 450
        | 454 | 460 | 471 | 472 | 492 | 495 | 496 | 500 | 515 | 522 | 523 | 524 | 540
        | 542 | 545 | 550 | 558 | 562 => "query against game state not held by ScriptVm",
        1 | 18 | 24 | 27 | 31 | 32 | 36 | 45 | 49 | 50 => {
            "query against game state not held by ScriptVm"
        }
        _ => "effect not modelled in ScriptVm yet (Phase 2 seam)",
    }
}

fn apply_op(stack: &mut Vec<Value>, kind: OpKind) {
    match kind {
        OpKind::Not => {
            let a = stack.pop().unwrap_or_default();
            stack.push(Value::Num((!a.truthy()) as i32 as f64));
        }
        OpKind::Neg => {
            let a = stack.pop().unwrap_or_default();
            stack.push(Value::Num(-a.as_num()));
        }
        _ => {
            let b = stack.pop().unwrap_or_default();
            let a = stack.pop().unwrap_or_default();
            let (x, y) = (a.as_num(), b.as_num());
            let v = match kind {
                OpKind::Add => x + y,
                OpKind::Sub => x - y,
                OpKind::Mul => x * y,
                OpKind::Div => x / y,
                OpKind::Mod => x % y,
                OpKind::Eq => (x == y) as i32 as f64,
                OpKind::Ne => (x != y) as i32 as f64,
                OpKind::Lt => (x < y) as i32 as f64,
                OpKind::Gt => (x > y) as i32 as f64,
                OpKind::Le => (x <= y) as i32 as f64,
                OpKind::Ge => (x >= y) as i32 as f64,
                OpKind::And => (a.truthy() && b.truthy()) as i32 as f64,
                OpKind::Or => (a.truthy() || b.truthy()) as i32 as f64,
                OpKind::Not | OpKind::Neg => unreachable!(),
            };
            stack.push(Value::Num(v));
        }
    }
}

/// Execute one block of a decoded program (or the top level when
/// `block_type` is None) in the given instance.
pub fn execute_block(
    vm: &mut ScriptVm,
    program: &Program,
    ctx: &ScriptContext,
    instance: &mut ScriptInstance,
    block_type: Option<u16>,
) -> ExecReport {
    let mut env = Env { vm, ctx, instance, report: ExecReport::default() };
    match block_type {
        None => env.exec_stmts(&program.top_level),
        Some(bt) => {
            for block in &program.blocks {
                if block.block_type == bt {
                    env.exec_stmts(&block.body);
                    if env.report.returned {
                        break;
                    }
                }
            }
        }
    }
    env.report
}

/// Execute one block type of a decoded program, restricted to the
/// blocks for which `gate` returns true. The engine's event layer
/// uses this to honour `Begin` parameters — e.g. `Begin OnActivate
/// PlayerRef` is entered only for that activator and `Begin MenuMode
/// 1007` only in that menu — the same filtering the original performs
/// before entering a block. [`execute_block`] is the ungated form.
pub fn execute_block_where(
    vm: &mut ScriptVm,
    program: &Program,
    ctx: &ScriptContext,
    instance: &mut ScriptInstance,
    block_type: u16,
    gate: &dyn Fn(&Block, &ScriptContext) -> bool,
) -> ExecReport {
    let mut env = Env { vm, ctx, instance, report: ExecReport::default() };
    for block in &program.blocks {
        if block.block_type == block_type && gate(block, ctx) {
            env.exec_stmts(&block.body);
            if env.report.returned {
                break;
            }
        }
    }
    env.report
}

/// Execute a whole program: top-level statements, then every block
/// in order (used by the differential harness's sandbox pass).
pub fn execute_all(
    vm: &mut ScriptVm,
    program: &Program,
    ctx: &ScriptContext,
    instance: &mut ScriptInstance,
) -> ExecReport {
    let mut env = Env { vm, ctx, instance, report: ExecReport::default() };
    env.exec_stmts(&program.top_level);
    for block in &program.blocks {
        env.report.returned = false;
        env.exec_stmts(&block.body);
    }
    env.report
}

/// Per-function dispatch statistics over a decoded program, without
/// executing: (statement-opcode counts, per-function call counts at
/// statement level, per-function call counts inside expressions).
pub fn census_of(
    program: &Program,
) -> (HashMap<String, usize>, HashMap<u16, usize>, HashMap<u16, usize>) {
    let mut opcodes: HashMap<String, usize> = HashMap::new();
    let mut stmt_calls: HashMap<u16, usize> = HashMap::new();
    let mut expr_calls: HashMap<u16, usize> = HashMap::new();
    fn bump<K: std::hash::Hash + Eq>(m: &mut HashMap<K, usize>, k: K) {
        *m.entry(k).or_insert(0) += 1;
    }
    fn walk_expr(expr: &Expr, expr_calls: &mut HashMap<u16, usize>) {
        for token in &expr.tokens {
            match token {
                ExprToken::Call(c) => {
                    bump(expr_calls, c.function);
                    for a in &c.args {
                        walk_operand(a, expr_calls);
                    }
                }
                ExprToken::Push(op) => walk_operand(op, expr_calls),
                ExprToken::Op(_) => {}
            }
        }
    }
    fn walk_operand(op: &Operand, expr_calls: &mut HashMap<u16, usize>) {
        if let Operand::Call(c) = op {
            bump(expr_calls, c.function);
            for a in &c.args {
                walk_operand(a, expr_calls);
            }
        }
    }
    fn walk_stmts(
        stmts: &[Stmt],
        opcodes: &mut HashMap<String, usize>,
        stmt_calls: &mut HashMap<u16, usize>,
        expr_calls: &mut HashMap<u16, usize>,
    ) {
        for stmt in stmts {
            match stmt {
                Stmt::Set { expr, .. } => {
                    bump(opcodes, "set".to_string());
                    walk_expr(expr, expr_calls);
                }
                Stmt::If { cond, .. } => {
                    bump(opcodes, "if".to_string());
                    walk_expr(cond, expr_calls);
                }
                Stmt::ElseIf { cond, .. } => {
                    bump(opcodes, "elseif".to_string());
                    walk_expr(cond, expr_calls);
                }
                Stmt::Else { .. } => bump(opcodes, "else".to_string()),
                Stmt::EndIf => bump(opcodes, "endif".to_string()),
                Stmt::Call(c) => {
                    bump(stmt_calls, c.function);
                    for a in &c.args {
                        walk_operand(a, expr_calls);
                    }
                }
                Stmt::Return => bump(opcodes, "return".to_string()),
            }
        }
    }
    if program.has_header {
        bump(&mut opcodes, "header".to_string());
    }
    walk_stmts(&program.top_level, &mut opcodes, &mut stmt_calls, &mut expr_calls);
    for block in &program.blocks {
        bump(&mut opcodes, "begin".to_string());
        bump(&mut opcodes, "end".to_string());
        walk_stmts(&block.body, &mut opcodes, &mut stmt_calls, &mut expr_calls);
    }
    (opcodes, stmt_calls, expr_calls)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::vm::ScriptVm;
    // Real SCDA blob, owning record form 0x000834f6
    const BLOB_ONDEATH_SETSTAGE: &[u8] = &[0x1d, 0x00, 0x00, 0x00, 0x10, 0x00, 0x08, 0x00, 0x0a, 0x00, 0x12, 0x00, 0x00, 0x00, 0x00, 0x00, 0x39, 0x10, 0x0a, 0x00, 0x02, 0x00, 0x72, 0x01, 0x00, 0x6e, 0x0b, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00];
    // Real SCDA blob, owning record form 0x000bc2c1
    const BLOB_IF_ELSEIF: &[u8] = &[0x1d, 0x00, 0x00, 0x00, 0x10, 0x00, 0x08, 0x00, 0x02, 0x00, 0x4d, 0x00, 0x00, 0x00, 0x00, 0x00, 0x16, 0x00, 0x14, 0x00, 0x01, 0x00, 0x10, 0x00, 0x20, 0x58, 0x69, 0x10, 0x05, 0x00, 0x01, 0x00, 0x72, 0x01, 0x00, 0x20, 0x31, 0x20, 0x3d, 0x3d, 0x59, 0x10, 0x0b, 0x00, 0x01, 0x00, 0x72, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x18, 0x00, 0x14, 0x00, 0x01, 0x00, 0x10, 0x00, 0x20, 0x58, 0x69, 0x10, 0x05, 0x00, 0x01, 0x00, 0x72, 0x03, 0x00, 0x20, 0x31, 0x20, 0x3d, 0x3d, 0x0d, 0x10, 0x02, 0x00, 0x00, 0x00, 0x19, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00];
    // Real SCDA blob, owning record form 0x00038996 (`set PipesRepairedCount to -1`)
    const BLOB_POSTFIX_NEGATION: &[u8] = &[0x1d, 0x00, 0x00, 0x00, 0x10, 0x00, 0x06, 0x00, 0x00, 0x00, 0x31, 0x00, 0x00, 0x00, 0x16, 0x00, 0x0d, 0x00, 0x02, 0x00, 0x09, 0x00, 0x20, 0x73, 0x03, 0x00, 0x20, 0x33, 0x20, 0x3e, 0x3d, 0x15, 0x00, 0x07, 0x00, 0x73, 0x04, 0x00, 0x02, 0x00, 0x20, 0x31, 0x15, 0x00, 0x09, 0x00, 0x73, 0x03, 0x00, 0x04, 0x00, 0x20, 0x31, 0x20, 0x7e, 0x19, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00];
    // Real SCDA blob with a ShowMessage call, form 0x000792ac
    const BLOB_SHOW_MESSAGE: &[u8] = &[0x1d, 0x00, 0x00, 0x00, 0x10, 0x00, 0x08, 0x00, 0x02, 0x00, 0x61, 0x00, 0x00, 0x00, 0x00, 0x00, 0x16, 0x00, 0x14, 0x00, 0x05, 0x00, 0x10, 0x00, 0x20, 0x58, 0x69, 0x10, 0x05, 0x00, 0x01, 0x00, 0x72, 0x01, 0x00, 0x20, 0x31, 0x20, 0x3d, 0x3d, 0x16, 0x00, 0x15, 0x00, 0x01, 0x00, 0x11, 0x00, 0x20, 0x58, 0x3a, 0x10, 0x05, 0x00, 0x01, 0x00, 0x72, 0x02, 0x00, 0x20, 0x32, 0x35, 0x20, 0x3d, 0x3d, 0x59, 0x10, 0x0b, 0x00, 0x01, 0x00, 0x72, 0x03, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x17, 0x00, 0x02, 0x00, 0x01, 0x00, 0x59, 0x10, 0x0b, 0x00, 0x01, 0x00, 0x72, 0x04, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x19, 0x00, 0x00, 0x00, 0x19, 0x00, 0x00, 0x00, 0x11, 0x00, 0x00, 0x00];
    fn ctx_with_refs(refs: Vec<FormId>) -> ScriptContext {
        ScriptContext {
            refs: refs.into_iter().map(RefEntry::Form).collect(),
            self_ref: Some(FormId(0x999)),
            action_ref: None,
        }
    }

    #[test]
    fn real_blob_ondeath_setstage_decodes_and_runs() {
        let program = decode(BLOB_ONDEATH_SETSTAGE).expect("decode");
        assert!(program.has_header);
        assert_eq!(program.blocks.len(), 1);
        assert_eq!(program.blocks[0].block_type, block_type::ON_DEATH);
        // The block body is a single SetStage call with (quest, stage) args.
        assert_eq!(program.blocks[0].body.len(), 1);
        match &program.blocks[0].body[0] {
            Stmt::Call(c) => assert_eq!(c.function, 57),
            other => panic!("expected SetStage call, got {other:?}"),
        }
        // Execute with ref 1 = a quest form: the stage must be recorded.
        let quest = FormId(0x1111);
        let mut vm = ScriptVm::default();
        let ctx = ctx_with_refs(vec![quest]);
        let mut instance = ScriptInstance::default();
        let report = execute_block(&mut vm, &program, &ctx, &mut instance, Some(block_type::ON_DEATH));
        assert!(report.unknown_functions.is_empty());
        assert_eq!(vm.get_stage(quest), 11);
    }

    #[test]
    fn get_player_name_requests_text_edit_menu() {
        // GetPlayerName (idx 481、引数なし): 名前入力メニュー
        // (TextEditMenu) の表示要求が chargen_events へ積まれる。
        // 同定根拠: exe ScriptFunction テーブル idx 481 =
        // getplayername (scda_table.rs)。CG00 ステージ 40 の結果
        // スクリプトが呼ぶ。本アームが無いと seam に落ちて
        // 名前入力が開かない。
        let mut vm = ScriptVm::default();
        let ctx = ctx_with_refs(vec![]);
        let mut instance = ScriptInstance::default();
        // 呼び出し文: opcode 0x11E1 (call | 481), 長さ 2, 引数個数 0
        let call: &[u8] = &[0xE1, 0x11, 0x02, 0x00, 0x00, 0x00];
        let program = decode(call).expect("decode GetPlayerName");
        let report = execute_all(&mut vm, &program, &ctx, &mut instance);
        assert!(report.seam_calls.is_empty(), "seams: {:?}", report.seam_calls);
        assert_eq!(vm.chargen_events, vec!["GetPlayerName".to_string()]);
    }

    #[test]
    fn quest_flag_commands_follow_canon_model() {
        // 参照元: 原典 TESQuest +0x3C フラグモデル — StartQuest (FUN_00525000) /
        // StopQuest (FUN_00525050) は SetEnabled (FUN_0055c690) 経由の bit0 操作、
        // CompleteQuest (FUN_005250a0) は bit1、GetQuestRunning (FUN_0050fbe0) は
        // bit0、GetQuestCompleted (FUN_0050fc30) は bit1 を返す。
        // 呼び出しの引数形は実 SCDA で確認済み: StartQuest は
        // (quest ref) の 1 引数 (実例 SCPT 0x0007c118)、SetObjectiveCompleted は
        // (quest ref, objective, flag) の 3 引数 (実例 SCPT 0x0005AE60)。
        let quest = FormId(0x1111);
        let mut vm = ScriptVm::default();
        vm.quest_manager.register_quest(fo3_esm::QuestRecord {
            form_id: quest,
            editor_id: "TQ".to_string(),
            ..Default::default()
        });
        let ctx = ctx_with_refs(vec![quest]);
        let mut instance = ScriptInstance::new(8);

        // StartQuest (54): data = [count 1]['r' 1]
        let start: &[u8] = &[0x36, 0x10, 0x05, 0x00, 0x01, 0x00, 0x72, 0x01, 0x00];
        let program = decode(start).expect("decode StartQuest");
        let report = execute_all(&mut vm, &program, &ctx, &mut instance);
        assert!(report.seam_calls.is_empty(), "seams: {:?}", report.seam_calls);
        assert!(vm.quest_manager.is_quest_running(quest));
        assert!(!vm.quest_manager.is_quest_completed(quest));
        assert_eq!(vm.get_stage(quest), 0, "StartQuest はステージに触れない");

        // set var1 to GetQuestRunning(quest) — X 呼び出し (fn 0x1038)
        let get_running: &[u8] = &[
            0x15, 0x00, 0x0f, 0x00, 0x73, 0x01, 0x00, 0x0a, 0x00, 0x58, 0x38, 0x10, 0x05, 0x00,
            0x01, 0x00, 0x72, 0x01, 0x00,
        ];
        let program = decode(get_running).expect("decode GetQuestRunning set");
        execute_all(&mut vm, &program, &ctx, &mut instance);
        assert_eq!(instance.get(1), Value::Num(1.0));

        // SetObjectiveCompleted (418): (quest ref, 85, 1)
        let set_obj: &[u8] = &[
            0xa2, 0x11, 0x0f, 0x00, 0x03, 0x00, 0x72, 0x01, 0x00, 0x6e, 0x55, 0x00, 0x00, 0x00,
            0x6e, 0x01, 0x00, 0x00, 0x00,
        ];
        let program = decode(set_obj).expect("decode SetObjectiveCompleted");
        let report = execute_all(&mut vm, &program, &ctx, &mut instance);
        assert!(report.seam_calls.is_empty(), "seams: {:?}", report.seam_calls);
        assert!(vm.quest_manager.is_objective_completed(quest, 85));
        assert!(!vm.quest_manager.is_objective_completed(quest, 10));

        // set var3 to GetObjectiveCompleted(quest, 85) — X 呼び出し (fn 0x11a4)
        let get_obj: &[u8] = &[
            0x15, 0x00, 0x14, 0x00, 0x73, 0x03, 0x00, 0x0f, 0x00, 0x58, 0xa4, 0x11, 0x0a, 0x00,
            0x02, 0x00, 0x72, 0x01, 0x00, 0x6e, 0x55, 0x00, 0x00, 0x00,
        ];
        let program = decode(get_obj).expect("decode GetObjectiveCompleted set");
        execute_all(&mut vm, &program, &ctx, &mut instance);
        assert_eq!(instance.get(3), Value::Num(1.0));

        // StopQuest (55): 無効化のみで、完了にはならない
        let stop: &[u8] = &[0x37, 0x10, 0x05, 0x00, 0x01, 0x00, 0x72, 0x01, 0x00];
        let program = decode(stop).expect("decode StopQuest");
        execute_all(&mut vm, &program, &ctx, &mut instance);
        assert!(!vm.quest_manager.is_quest_running(quest));
        assert!(!vm.quest_manager.is_quest_completed(quest));
        let program = decode(get_running).expect("decode GetQuestRunning set");
        execute_all(&mut vm, &program, &ctx, &mut instance);
        assert_eq!(instance.get(1), Value::Num(0.0));

        // CompleteQuest (113) → GetQuestCompleted (546) が 1 を返す
        let complete: &[u8] = &[0x71, 0x10, 0x05, 0x00, 0x01, 0x00, 0x72, 0x01, 0x00];
        let program = decode(complete).expect("decode CompleteQuest");
        execute_all(&mut vm, &program, &ctx, &mut instance);
        assert!(vm.quest_manager.is_quest_completed(quest));
        let get_completed: &[u8] = &[
            0x15, 0x00, 0x0f, 0x00, 0x73, 0x02, 0x00, 0x0a, 0x00, 0x58, 0x22, 0x12, 0x05, 0x00,
            0x01, 0x00, 0x72, 0x01, 0x00,
        ];
        let program = decode(get_completed).expect("decode GetQuestCompleted set");
        execute_all(&mut vm, &program, &ctx, &mut instance);
        assert_eq!(instance.get(2), Value::Num(1.0));
    }

    #[test]
    fn real_blob_if_elseif_chain_decodes_and_runs() {
        let program = decode(BLOB_IF_ELSEIF).expect("decode");
        let mut vm = ScriptVm::default();
        let ctx = ctx_with_refs(vec![FormId(0x14), FormId(0x2222)]);
        let mut instance = ScriptInstance::new(8);
        let report = execute_all(&mut vm, &program, &ctx, &mut instance);
        assert!(report.unknown_functions.is_empty(), "unknown: {:?}", report.unknown_functions);
        assert!(report.statements_executed > 0);
    }

    #[test]
    fn real_blob_postfix_negation_decodes() {
        let program = decode(BLOB_POSTFIX_NEGATION).expect("decode");
        // The script's expressions use postfix operators incl. '~' (Neg).
        let mut saw_neg = false;
        let mut walk = |expr: &Expr| {
            for t in &expr.tokens {
                if matches!(t, ExprToken::Op(OpKind::Neg)) {
                    saw_neg = true;
                }
            }
        };
        for block in &program.blocks {
            for stmt in &block.body {
                match stmt {
                    Stmt::Set { expr, .. } => walk(expr),
                    Stmt::If { cond, .. } | Stmt::ElseIf { cond, .. } => walk(cond),
                    _ => {}
                }
            }
        }
        assert!(saw_neg, "expected a '~' unary negation in the real arithmetic script");
        let mut vm = ScriptVm::default();
        let ctx = ctx_with_refs(vec![FormId(0x14)]);
        let mut instance = ScriptInstance::new(16);
        // The script is `if (var3 >= 3) { var4 = 1; var3 = -1 }` — seed
        // var3 so the branch is taken.
        instance.set(3, Value::Num(5.0));
        let report = execute_all(&mut vm, &program, &ctx, &mut instance);
        assert!(report.unknown_functions.is_empty());
        assert_eq!(instance.get(3), Value::Num(-1.0));
        assert_eq!(instance.get(4), Value::Num(1.0));
    }

    #[test]
    fn real_blob_show_message_uses_special_framing() {
        let program = decode(BLOB_SHOW_MESSAGE).expect("decode");
        let mut found = false;
        for block in &program.blocks {
            for stmt in &block.body {
                if let Stmt::Call(c) = stmt {
                    if c.function == 89 {
                        found = true;
                        assert_eq!(c.special, SpecialForm::ShowMessage);
                    }
                }
            }
        }
        for stmt in &program.top_level {
            if let Stmt::Call(c) = stmt {
                if c.function == 89 {
                    found = true;
                    assert_eq!(c.special, SpecialForm::ShowMessage);
                }
            }
        }
        assert!(found, "fixture must contain a ShowMessage call");
    }

    #[test]
    fn truncated_blob_is_an_error_not_a_silent_ok() {
        let half = &BLOB_ONDEATH_SETSTAGE[..BLOB_ONDEATH_SETSTAGE.len() - 3];
        assert!(decode(half).is_err());
        assert!(decode(&[0x10, 0x00]).is_err());
        assert!(decode(&[0xFF, 0xFF, 0x00, 0x00]).is_err());
    }

    #[test]
    fn corrupted_begin_size_is_rejected() {
        let mut blob = BLOB_ONDEATH_SETSTAGE.to_vec();
        // Begin body_size lives at offset 10 (after header + Begin header + blocktype).
        blob[10] = blob[10].wrapping_add(1);
        assert!(matches!(decode(&blob), Err(ScdaError::BeginSizeMismatch { .. })));
    }

    #[test]
    fn set_and_if_semantics() {
        // Hand-built result script:
        //   set x to 2 + 3 * 4   (postfix: 2 3 4 * +)
        //   if x == 14  ->  set y to 1   else-branch skipped
        //   set z to 9 ~  (z = -9)
        let mut blob: Vec<u8> = Vec::new();
        let push_set = |blob: &mut Vec<u8>, var: u16, expr: &[u8]| {
            let mut data = vec![b's', (var & 0xff) as u8, (var >> 8) as u8];
            data.extend_from_slice(&(expr.len() as u16).to_le_bytes());
            data.extend_from_slice(expr);
            blob.extend_from_slice(&0x15u16.to_le_bytes());
            blob.extend_from_slice(&(data.len() as u16).to_le_bytes());
            blob.extend_from_slice(&data);
        };
        // 2 3 4 * +
        push_set(&mut blob, 1, b"2 3 4 * +");
        // if (x == 14) with skip=1 over the single Set in its body
        let mut ifdata = Vec::new();
        ifdata.extend_from_slice(&1u16.to_le_bytes()); // skip
        let cond: &[u8] = b"s\x01\x00 14 ==";
        ifdata.extend_from_slice(&(cond.len() as u16).to_le_bytes());
        ifdata.extend_from_slice(cond);
        blob.extend_from_slice(&0x16u16.to_le_bytes());
        blob.extend_from_slice(&(ifdata.len() as u16).to_le_bytes());
        blob.extend_from_slice(&ifdata);
        push_set(&mut blob, 2, b"1");
        // endif
        blob.extend_from_slice(&0x19u16.to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes());
        // set z to 9 ~
        push_set(&mut blob, 3, b"9 ~");

        let program = decode(&blob).expect("decode hand-built script");
        let mut vm = ScriptVm::default();
        let ctx = ctx_with_refs(vec![]);
        let mut instance = ScriptInstance::new(4);
        let report = execute_block(&mut vm, &program, &ctx, &mut instance, None);
        assert_eq!(instance.get(1), Value::Num(14.0));
        assert_eq!(instance.get(2), Value::Num(1.0));
        assert_eq!(instance.get(3), Value::Num(-9.0));
        assert!(report.unknown_functions.is_empty());
    }

    #[test]
    fn unknown_function_index_is_reported_not_silent() {
        // A call to fn 0x2AA (682) — not in the table — inside a block-less
        // result script. Decode must succeed (generic framing), execution
        // must record it in unknown_functions.
        let mut blob: Vec<u8> = Vec::new();
        blob.extend_from_slice(&0x12AAu16.to_le_bytes());
        blob.extend_from_slice(&2u16.to_le_bytes());
        blob.extend_from_slice(&0u16.to_le_bytes()); // param count 0
        let program = decode(&blob).expect("decode unknown-fn call");
        let mut vm = ScriptVm::default();
        let ctx = ctx_with_refs(vec![]);
        let mut instance = ScriptInstance::default();
        let report = execute_block(&mut vm, &program, &ctx, &mut instance, None);
        assert_eq!(report.unknown_functions, vec![0x2AA]);
    }
}
