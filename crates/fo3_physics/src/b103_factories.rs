//! Heap-factory create functions. The allocator is a seam: canon obtains the thread
//! heap and allocates (size, tag 0x1f); the size word is stored at offset 4 and the
//! reference count starts at 1. Allocation itself is modernisation-layer; the trace
//! modelled here is: requested size/tag, stored size word, and constructor arguments
//! in canon order (including the swaps canon spells out).
pub trait Heap { fn alloc(&mut self, size: u32, tag: u32) -> u32; }
pub const TAG: u32 = 0x1f;
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct AllocRec { pub size: u32, pub tag: u32, pub stored_size_word: u16 }
fn alloc<H: Heap>(h: &mut H, size: u32) -> AllocRec { let _ = h.alloc(size, TAG); AllocRec { size, tag: TAG, stored_size_word: size as u16 } }
/// 009c4740: alloc 0x14; size word 0x14, refs 1; Item(value) with a=b=c=0xffff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Item { pub value: i32, pub a: u16, pub b: u16, pub c: u16, pub refs: i16 }
pub fn f_009c4740<H: Heap>(h: &mut H, value: i32) -> (AllocRec, Item) { (alloc(h, 0x14), Item { value, a: 0xffff, b: 0xffff, c: 0xffff, refs: 1 }) }
/// Constructor-argument records for the forwarding factories.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct CtorArgs { pub args: [i32; 4] }
/// 009c0050: construct with (a, b, c, d) unchanged. Object size is the operator-new size
/// argument in canon (modelled by the caller's heap request); refs start at 1 in the base ctor seam.
pub fn f_009c0050(a: i32, b: i32, c: i32, d: i32) -> CtorArgs { CtorArgs { args: [a, b, c, d] } }
/// 009c0090: derived ctor forwards (a,b,c,d) but its BASE ctor receives (b, a, c, d).
pub fn f_009c0090(a: i32, b: i32, c: i32, d: i32) -> CtorArgs { CtorArgs { args: [b, a, c, d] } }
/// 009d1f80 / 009d2df0 / 009d4080: derived factories forwarding (a, b, c, d) unchanged.
pub fn f_009d1f80(a: i32, b: i32, c: i32, d: i32) -> CtorArgs { CtorArgs { args: [a, b, c, d] } }
pub fn f_009d2df0(a: i32, b: i32, c: i32, d: i32) -> CtorArgs { CtorArgs { args: [a, b, c, d] } }
pub fn f_009d4080(a: i32, b: i32, c: i32, d: i32) -> CtorArgs { CtorArgs { args: [a, b, c, d] } }
/// 009c0910 / 009c09c0 / 009c6f70: object built from (source, value): stored value = 4th arg;
/// the 16-byte block at source+0x20 is copied into the object (seam copy recorded as source id + offset).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SrcObj { pub value: i32, pub copy_src: usize, pub copy_offset: usize, pub quad: [i32; 4], pub refs: i16 }
fn src_obj(src: usize, v: i32) -> SrcObj { SrcObj { value: v, copy_src: src, copy_offset: 0x20, quad: [-1, -1, -1, -1], refs: 1 } }
pub fn f_009c0910(src: usize, v: i32) -> SrcObj { src_obj(src, v) }
pub fn f_009c09c0(src: usize, v: i32) -> SrcObj { src_obj(src, v) }
pub fn f_009c6f70(src: usize, v: i32) -> SrcObj { let mut o = src_obj(src, v); o.quad = [0, 0, 0, 0]; o } // 6f70 mid-ctor: unk0C=-1 handled in value chain; quad is the copied block itself (no -1 init)
/// 009c5bb0 family (5bb0/5bf0/8030/80a0/97e0, identical canon shape): alloc 0x10,
/// base ctor takes the 4th argument only: unk06=1, unk08=a, unk0C=0xffff.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct SmallObj { pub alloc: AllocRec, pub unk06: u16, pub unk08: i32, pub unk0c: u16 }
fn small<H: Heap>(h: &mut H, a: i32) -> SmallObj { SmallObj { alloc: alloc(h, 0x10), unk06: 1, unk08: a, unk0c: 0xffff } }
pub fn f_009c5bb0<H: Heap>(h: &mut H, a: i32) -> SmallObj { small(h, a) }
pub fn f_009c5bf0<H: Heap>(h: &mut H, a: i32) -> SmallObj { small(h, a) }
pub fn f_009c8030<H: Heap>(h: &mut H, a: i32) -> SmallObj { small(h, a) }
pub fn f_009c80a0<H: Heap>(h: &mut H, a: i32) -> SmallObj { small(h, a) }
pub fn f_009c97e0<H: Heap>(h: &mut H, a: i32) -> SmallObj { small(h, a) }
/// 009d1f40: alloc sizeof(Object)=0x38, stored size word = 0x38, then ctor seam (a,b,c,d).
pub fn f_009d1f40<H: Heap>(h: &mut H, a: i32, b: i32, c: i32, d: i32) -> (AllocRec, CtorArgs) { (alloc(h, 0x38), CtorArgs { args: [a, b, c, d] }) }
/// 009d2db0: alloc 0x38, memSize=0x38, then ctor seam (a,b,c,d).
pub fn f_009d2db0<H: Heap>(h: &mut H, a: i32, b: i32, c: i32, d: i32) -> (AllocRec, CtorArgs) { (alloc(h, 0x38), CtorArgs { args: [a, b, c, d] }) }
/// 009d35d0: alloc 0x14 tag 0x1f, size word 0x14, then init seam with (a1,a2,a3,a4).
pub fn f_009d35d0<H: Heap>(h: &mut H, a1: i32, a2: i32, a3: i32, a4: i32) -> (AllocRec, CtorArgs) { (alloc(h, 0x14), CtorArgs { args: [a1, a2, a3, a4] }) }
/// 009c6ee0: alloc 0x20; fields: unk08=d, size word 0x20, unk06=1, vtbl = seam id,
/// unk0c=0xffff (as i16 -1), and the 16-byte block at *(b)+0x20 copied to rot (seam source recorded).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct NodeRec { pub alloc: AllocRec, pub unk08: i32, pub unk06: i16, pub vtbl: u32, pub unk0c: i16, pub copy_src_base: usize }
pub fn f_009c6ee0<H: Heap>(h: &mut H, b_base: usize, d: i32, vtbl_seam: u32) -> NodeRec { NodeRec { alloc: alloc(h, 0x20), unk08: d, unk06: 1, vtbl: vtbl_seam, unk0c: -1, copy_src_base: b_base } }
/// 009cc850: flag!=0 -> alloc 0x80, size 0x80, init seam (a,b,flag), vtbl seam stored;
/// flag==0 -> alloc 0x30, size 0x30, init seam (a,b,0) whose return value is returned.
pub fn f_009cc850<H: Heap>(h: &mut H, a: i32, b: i32, flag: i32, init: &mut dyn FnMut(i32, i32, i32) -> u32) -> (AllocRec, u32) {
    if flag != 0 { let r = alloc(h, 0x80); let v = init(a, b, flag); (r, v) } else { let r = alloc(h, 0x30); let v = init(a, b, 0); (r, v) }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[derive(Default)] struct H { calls: Vec<(u32, u32)> }
    impl Heap for H { fn alloc(&mut self, size: u32, tag: u32) -> u32 { self.calls.push((size, tag)); 0 } }
    #[test] fn swap_and_forward() { assert_eq!(f_009c0090(1, 2, 3, 4).args, [2, 1, 3, 4]); assert_eq!(f_009c0050(1, 2, 3, 4).args, [1, 2, 3, 4]); assert_eq!(f_009d4080(5, 6, 7, 8).args, [5, 6, 7, 8]); }
    #[test] fn item_factory() { let mut h = H::default(); let (r, it) = f_009c4740(&mut h, 42); assert_eq!(h.calls, vec![(0x14, 0x1f)]); assert_eq!(r.stored_size_word, 0x14); assert_eq!((it.value, it.a, it.refs), (42, 0xffff, 1)); }
    #[test] fn small_factory() { let mut h = H::default(); let o = f_009c5bb0(&mut h, 77); assert_eq!(h.calls, vec![(0x10, 0x1f)]); assert_eq!((o.unk06, o.unk08, o.unk0c), (1, 77, 0xffff)); }
    #[test] fn cc850_branches() { let mut h = H::default(); let (r, _) = f_009cc850(&mut h, 0, 0, 1, &mut |_a, _b, c| c as u32); assert_eq!(r.size, 0x80); let mut h = H::default(); let (r, _) = f_009cc850(&mut h, 0, 0, 0, &mut |_a, _b, c| c as u32); assert_eq!(r.size, 0x30); }
}
