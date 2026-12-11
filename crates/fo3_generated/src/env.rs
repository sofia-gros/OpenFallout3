//! Runtime environment for generated reference implementations.
//!
//! Model (mirrors the Phase 2 harness pilot):
//! - Every canon global lives in a cell (byte vector) loaded from the case
//!   file's SET data, keyed by the global's base symbol name.
//! - Every struct object lives in the byte fixture, addressed by a u32
//!   offset; PTR_NULL (u32::MAX) is the null pointer. Struct locals are
//!   bump-allocated from LOCAL_REGION.
//! - The diagnostic print sink is modeled by Env::print carrying the real
//!   format string (diagnostic strings are trace elements by adjudication).

use std::collections::HashMap;

pub const PTR_NULL: u32 = u32::MAX;
pub const LOCAL_REGION: u32 = 3_000_000;

#[derive(Clone, Copy)]
pub enum Str {
    Lit(&'static str),
    Global(usize),
}

pub trait CellVal: Copy {
    fn read(bytes: &[u8]) -> Self;
    fn write(self, bytes: &mut [u8]);
}

macro_rules! cellval_num {
    ($t:ty, $n:expr) => {
        impl CellVal for $t {
            fn read(bytes: &[u8]) -> Self {
                let mut b = [0u8; $n];
                let m = bytes.len().min($n);
                b[..m].copy_from_slice(&bytes[..m]);
                <$t>::from_le_bytes(b)
            }
            fn write(self, bytes: &mut [u8]) {
                bytes[..$n].copy_from_slice(&self.to_le_bytes());
            }
        }
    };
}
cellval_num!(i8, 1);
cellval_num!(u8, 1);
cellval_num!(i16, 2);
cellval_num!(u16, 2);
cellval_num!(i32, 4);
cellval_num!(u32, 4);
cellval_num!(i64, 8);
cellval_num!(u64, 8);
cellval_num!(f32, 4);
cellval_num!(f64, 8);

impl CellVal for bool {
    fn read(bytes: &[u8]) -> Self {
        bytes.first().copied().unwrap_or(0) != 0
    }
    fn write(self, bytes: &mut [u8]) {
        if !bytes.is_empty() {
            bytes[0] = self as u8;
        }
    }
}

pub struct Env {
    pub cells: Vec<Vec<u8>>,
    pub fixture: Vec<u8>,
    pub prints: Vec<(String, u64)>,
    pub next_local: u32,
    /// Materialized globals: cell index -> (fixture base, size). A global
    /// is materialized when generated code needs its address or treats it
    /// as a fixture object (struct globals, arrays of structs). Cell reads
    /// and writes of a materialized global are redirected to the fixture
    /// copy so both views stay coherent within a run.
    pub objs: Vec<Option<(u32, u32)>>,
}

impl Env {
    pub fn new() -> Self {
        Env { cells: Vec::new(), fixture: Vec::new(), prints: Vec::new(), next_local: LOCAL_REGION, objs: Vec::new() }
    }

    fn obj_off(&self, idx: usize, off: usize) -> Option<usize> {
        match self.objs.get(idx) {
            Some(Some((base, _size))) => Some(*base as usize + off),
            _ => None,
        }
    }

    pub fn obj_base(&mut self, idx: usize, size: u32) -> u32 {
        if idx >= self.objs.len() {
            self.objs.resize(idx + 1, None);
        }
        if let Some((base, _)) = self.objs[idx] {
            return base;
        }
        let base = self.alloc(size as usize);
        let need = base as usize + size as usize;
        if self.fixture.len() < need {
            self.fixture.resize(need, 0);
        }
        let src = self.cells.get(idx).cloned().unwrap_or_default();
        for i in 0..size as usize {
            self.fixture[base as usize + i] = src.get(i).copied().unwrap_or(0);
        }
        self.objs[idx] = Some((base, size));
        base
    }

    pub fn dematerialize_all(&mut self) {
        for idx in 0..self.objs.len() {
            if let Some((base, size)) = self.objs[idx] {
                if idx >= self.cells.len() {
                    self.cells.resize(idx + 1, Vec::new());
                }
                let cell = &mut self.cells[idx];
                if cell.len() < size as usize {
                    cell.resize(size as usize, 0);
                }
                let b = base as usize;
                if b + size as usize <= self.fixture.len() {
                    cell[..size as usize]
                        .copy_from_slice(&self.fixture[b..b + size as usize]);
                }
            }
        }
    }

    pub fn g<T: CellVal>(&self, idx: usize) -> T {
        if let Some(o) = self.obj_off(idx, 0) {
            if o < self.fixture.len() {
                return T::read(&self.fixture[o..]);
            }
            return T::read(&[]);
        }
        self.cells.get(idx).map(|c| T::read(c)).unwrap_or_else(|| T::read(&[]))
    }

    pub fn set_g<T: CellVal>(&mut self, idx: usize, v: T) {
        if let Some(o) = self.obj_off(idx, 0) {
            if o + 8 <= self.fixture.len() {
                v.write(&mut self.fixture[o..]);
            }
            return;
        }
        if idx >= self.cells.len() {
            self.cells.resize(idx + 1, Vec::new());
        }
        let cell = &mut self.cells[idx];
        if cell.len() < 8 {
            cell.resize(8, 0);
        }
        v.write(cell);
    }

    pub fn gptr(&self, idx: usize) -> u32 {
        let v = self.g::<u32>(idx);
        if v == 0 { PTR_NULL } else { v }
    }

    pub fn set_gptr(&mut self, idx: usize, v: u32) {
        self.set_g::<u32>(idx, if v == PTR_NULL { 0 } else { v });
    }

    pub fn cell<T: CellVal>(&self, idx: usize, off: usize) -> T {
        if let Some(o) = self.obj_off(idx, off) {
            if o < self.fixture.len() {
                return T::read(&self.fixture[o..]);
            }
            return T::read(&[]);
        }
        match self.cells.get(idx) {
            Some(c) if off < c.len() => T::read(&c[off..]),
            _ => T::read(&[]),
        }
    }

    pub fn set_cell<T: CellVal>(&mut self, idx: usize, off: usize, v: T) {
        if let Some(o) = self.obj_off(idx, off) {
            if o + 8 <= self.fixture.len() {
                v.write(&mut self.fixture[o..]);
            }
            return;
        }
        if idx >= self.cells.len() {
            self.cells.resize(idx + 1, Vec::new());
        }
        let cell = &mut self.cells[idx];
        if cell.len() < off + 8 {
            cell.resize(off + 8, 0);
        }
        v.write(&mut cell[off..]);
    }

    pub fn copy_bytes(&mut self, dst: u32, src: u32, n: u32) {
        let (d, s, n) = (dst as usize, src as usize, n as usize);
        if s + n <= self.fixture.len() && d + n <= self.fixture.len() {
            let tmp: Vec<u8> = self.fixture[s..s + n].to_vec();
            self.fixture[d..d + n].copy_from_slice(&tmp);
        }
    }

    pub fn lit_str(&mut self, bytes: &[u8]) -> u32 {
        let p = self.alloc(bytes.len() + 1);
        let need = p as usize + bytes.len() + 1;
        if self.fixture.len() < need {
            self.fixture.resize(need, 0);
        }
        self.fixture[p as usize..p as usize + bytes.len()].copy_from_slice(bytes);
        self.fixture[p as usize + bytes.len()] = 0;
        p
    }

    pub fn cstr_len(&self, idx: usize) -> u32 {
        match self.cells.get(idx) {
            Some(c) => c.iter().position(|&b| b == 0).unwrap_or(c.len()) as u32,
            None => 0,
        }
    }

    pub fn fix_strlen(&self, off: u32) -> u32 {
        let o = off as usize;
        if o >= self.fixture.len() {
            return 0;
        }
        self.fixture[o..].iter().position(|&b| b == 0)
            .unwrap_or(self.fixture.len() - o) as u32
    }

    pub fn fix_memset(&mut self, dst: u32, val: u8, n: u32) -> u32 {
        let (d, n) = (dst as usize, n as usize);
        if d < self.fixture.len() {
            let end = (d + n).min(self.fixture.len());
            for i in d..end {
                self.fixture[i] = val;
            }
        }
        dst
    }

    pub fn fix_memcpy(&mut self, dst: u32, src: u32, n: u32) -> u32 {
        self.copy_bytes(dst, src, n);
        dst
    }

    pub fn cell_memset(&mut self, idx: usize, val: u8, n: u32) -> u32 {
        if idx >= self.cells.len() {
            self.cells.resize(idx + 1, Vec::new());
        }
        let cell = &mut self.cells[idx];
        if cell.len() < n as usize {
            cell.resize(n as usize, 0);
        }
        for i in 0..n as usize {
            cell[i] = val;
        }
        0
    }

    pub fn cell_string(&self, idx: usize) -> String {
        match self.cells.get(idx) {
            Some(c) => {
                let end = c.iter().position(|&b| b == 0).unwrap_or(c.len());
                String::from_utf8_lossy(&c[..end]).into_owned()
            }
            None => String::new(),
        }
    }

    pub fn fix<T: CellVal>(&self, off: u32) -> T {
        let o = off as usize;
        if o < self.fixture.len() {
            T::read(&self.fixture[o..])
        } else {
            T::read(&[])
        }
    }

    pub fn set_fix<T: CellVal>(&mut self, off: u32, v: T) {
        let o = off as usize;
        if o + 8 <= self.fixture.len() {
            v.write(&mut self.fixture[o..]);
        }
    }

    pub fn alloc(&mut self, size: usize) -> u32 {
        let p = self.next_local;
        self.next_local += ((size + 3) & !3) as u32;
        p
    }

    pub fn print(&mut self, fmt: Str, value: f64) {
        let s = match fmt {
            Str::Lit(s) => s.to_string(),
            Str::Global(i) => self.cell_string(i),
        };
        self.prints.push((s, value.to_bits()));
    }
}

#[derive(Clone, Default)]
pub struct Arg {
    pub kind: String,
    pub u: u32,
    pub i: i32,
}

pub struct Io {
    pub args: Vec<Arg>,
    pub sets: HashMap<String, Vec<u8>>,
    pub fixture: Vec<u8>,
}

pub fn read_u64(fixture: &[u8], off: usize) -> u64 {
    let mut b = [0u8; 8];
    if off < fixture.len() {
        let m = (fixture.len() - off).min(8);
        b[..m].copy_from_slice(&fixture[off..off + m]);
    }
    u64::from_le_bytes(b)
}

impl Env {
    /// Pointer arithmetic with canon null semantics: the model's
    /// null (PTR_NULL) participates in arithmetic as the raw value 0,
    /// exactly like a canon null pointer. `off` is the already
    /// element-size-scaled byte offset.
    pub fn ptr_add(&self, p: u32, off: i64) -> u32 {
        if p == PTR_NULL {
            off as u32
        } else {
            p.wrapping_add(off as u32)
        }
    }

    /// Ordering key for pointers: null sorts as 0, every real model
    /// pointer above it; differences of keys equal differences of the
    /// pointers (the +1 bias cancels).
    pub fn ptr_key(&self, p: u32) -> i64 {
        if p == PTR_NULL {
            0
        } else {
            p as i64 + 1
        }
    }

    /// Round an f64 to a 24-bit mantissa (round-to-nearest-even),
    /// keeping the f64 exponent range: the value an x87 register
    /// holds for a single-precision operation at PC=24.
    pub fn r24(&self, x: f64) -> f64 {
        if !x.is_finite() || x == 0.0 {
            return x;
        }
        let mut bits = x.to_bits();
        let rem = bits & 0x1FFF_FFFF;
        let half = 0x1000_0000u64;
        if rem > half || (rem == half && ((bits >> 29) & 1) == 1) {
            bits += 0x2000_0000;
        }
        f64::from_bits(bits & !0x1FFF_FFFFu64)
    }

    /// x87 single-precision binary operation on register-form values
    /// (f64 carrying a 24-bit-mantissa value): a NaN operand wins
    /// over an operation-produced NaN, the left (accumulator)
    /// operand first -- the x87 NaN propagation rule, which differs
    /// from SSE's. The result is rounded to a 24-bit mantissa.
    fn x87_op(&self, a: f64, b: f64, f: fn(f64, f64) -> f64) -> f64 {
        const QUIET: u64 = 0x0008_0000_0000_0000;
        if a.is_nan() {
            return f64::from_bits(a.to_bits() | QUIET);
        }
        if b.is_nan() {
            return f64::from_bits(b.to_bits() | QUIET);
        }
        self.r24(f(a, b))
    }

    pub fn x87_add(&self, a: f64, b: f64) -> f64 {
        self.x87_op(a, b, |x, y| x + y)
    }

    pub fn x87_sub(&self, a: f64, b: f64) -> f64 {
        self.x87_op(a, b, |x, y| x - y)
    }

    pub fn x87_mul(&self, a: f64, b: f64) -> f64 {
        self.x87_op(a, b, |x, y| x * y)
    }

    pub fn x87_div(&self, a: f64, b: f64) -> f64 {
        self.x87_op(a, b, |x, y| x / y)
    }

    /// (int) cast of an x87 register value: truncation toward zero,
    /// with the x87 integer-indefinite result (0x8000...) on NaN or
    /// overflow, matching the canon _ftol behavior.
    pub fn x87_to_i64(&self, x: f64) -> i64 {
        if x.is_nan() || x >= 9.223372036854776e18 || x < -9.223372036854776e18 {
            i64::MIN
        } else {
            x as i64
        }
    }
}
