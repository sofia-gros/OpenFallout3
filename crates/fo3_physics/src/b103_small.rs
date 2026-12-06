//! Small self-contained canon bodies.
use crate::b103_vec4::Vec4;
/// 009c08e0: v = *p; v.w = f.
pub fn f_009c08e0(v: &mut Vec4, p: &Vec4, f: f32) { *v = *p; v.w = f; }
/// 009d4ae0: return data[stride * y + x].
pub fn f_009d4ae0(data: &[f32], stride: i32, x: i32, y: i32) -> f32 { data[(stride * y + x) as usize] }
/// 009d5000: if o non-null: w6 = 1; ac = 0xe; vt = seam table id.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obj5000 { pub w6: i16, pub ac: i32, pub vt: u32 }
pub fn f_009d5000(o: Option<&mut Obj5000>, vt_seam: u32) { if let Some(o) = o { o.w6 = 1; o.ac = 0xe; o.vt = vt_seam; } }
/// 009d5e10 / 009d5e80: field-by-field copy of the 0x40-byte record, returns self.
/// Field order in canon is offset order; modelled as a fixed array copy lane by lane.
pub fn f_009d5e10(dst: &mut [u32; 16], src: &[u32; 16]) { for i in 0..16 { dst[i] = src[i]; } }
pub fn f_009d5e80(dst: &mut [u32; 16], src: &[u32; 16]) { for i in 0..16 { dst[i] = src[i]; } }
/// 009d6fd0 / 009d70c0: forward (a, table_seam, b, c) to the seam callee; return its result.
pub fn f_009d6fd0(a: i32, b: i32, c: i32, table_seam: u32, callee: &mut dyn FnMut(i32, u32, i32, i32) -> i32) -> i32 { callee(a, table_seam, b, c) }
pub fn f_009d70c0(a: i32, b: i32, c: i32, table_seam: u32, callee: &mut dyn FnMut(i32, u32, i32, i32) -> i32) -> i32 { callee(a, table_seam, b, c) }
/// 009d70e0: forward (a, b, factory_seam.get(), global_seam) to the seam callee.
pub fn f_009d70e0(a: i32, b: i32, factory_value: usize, global_seam: i32, callee: &mut dyn FnMut(i32, i32, usize, i32)) { callee(a, b, factory_value, global_seam); }
/// 009d6320: unk06 = 1; vptr = seam table id; tail = (0, 0, 0x80000000); returns self.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Obj6320 { pub vptr: u32, pub unk06: u16, pub tail: [u32; 3] }
pub fn f_009d6320(o: &mut Obj6320, vtbl_seam: u32) { o.unk06 = 1; o.vptr = vtbl_seam; o.tail = [0, 0, 0x8000_0000]; }
/// 009cafa0: p = v; then r0..r2 = matrix rows (m0*, m1*, m2*) dot (p.x, p.y, p.z) in
/// canon term order (m00*x + m01*y + m02*z); r3 = 0.0.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct MatObj { pub m: [[f32; 3]; 3], pub v: Vec4, pub p: Vec4, pub r: [f32; 4] }
pub fn f_009cafa0(o: &mut MatObj) {
    o.p = o.v; let (x, y, z) = (o.p.x, o.p.y, o.p.z);
    o.r[0] = o.m[0][0] * x + o.m[0][1] * y + o.m[0][2] * z;
    o.r[1] = o.m[1][0] * x + o.m[1][1] * y + o.m[1][2] * z;
    o.r[2] = o.m[2][0] * x + o.m[2][1] * y + o.m[2][2] * z;
    o.r[3] = 0.0;
}
/// 009cb050: seam callee (src, c, a) runs first; then dst.byte2 = src.byte2.
pub fn f_009cb050(src: &[u8; 3], c: i32, a: i32, dst: &mut [u8; 3], callee: &mut dyn FnMut(&[u8; 3], i32, i32)) { callee(src, c, a); dst[2] = src[2]; }
/// 009cb070: for i in 0..2: if replacement[i] present: remove-reference on the old
/// holder's object (seam), then slot[i] = replacement[i].
pub fn f_009cb070(slots: &mut [usize; 2], replacements: &[usize; 2], remove_ref: &mut dyn FnMut(usize)) {
    for i in 0..2 { if replacements[i] != 0 { remove_ref(slots[i]); slots[i] = replacements[i]; } }
}
/// 009ddd20: for i in start..start+count: values[i] = *source; source += 1.
pub fn f_009ddd20(values: &mut [Vec4], start: i32, count: i32, source: &[Vec4]) {
    let end = start + count; let mut s = 0usize;
    for i in start..end { values[i as usize] = source[s]; s += 1; }
}
/// 009ddc20: first = table[index], second = table[index+1] (table = seam slice);
/// firstDot = vectors[second+8].dot3(vectors[first+5]); secondDot = vectors[first+8].dot3(same);
/// return seam combine(firstDot, secondDot).
pub fn f_009ddc20(index: i32, vectors: &[Vec4], table: &[i32], combine: &mut dyn FnMut(f32, f32) -> f32) -> f32 {
    let first = table[index as usize]; let second = table[(index + 1) as usize];
    let left = &vectors[(second + 8) as usize]; let middle = &vectors[(first + 5) as usize];
    let first_dot = left.dot3(middle);
    let second_dot = vectors[(first + 8) as usize].dot3(middle);
    combine(first_dot, second_dot)
}
/// Scheme command appends: 009df400 appends 10 and sets linear; 009df440 appends 11
/// and sets angular; 009df5c0 appends 0 only.
#[derive(Clone, Debug, PartialEq)]
pub struct SchemeOwner { pub commands: Vec<i32>, pub linear: bool, pub angular: bool }
pub fn f_009df400(o: &mut SchemeOwner) { o.commands.push(10); o.linear = true; }
pub fn f_009df440(o: &mut SchemeOwner) { o.commands.push(11); o.angular = true; }
pub fn f_009df5c0(o: &mut SchemeOwner) { o.commands.push(0); }
/// 009dd230: enabled = b; disabled = !b; if arg and arg.link and link.values present:
/// zero the four floats.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct LinkVals { pub values: Vec4 }
pub fn f_009dd230(enabled: &mut bool, disabled: &mut bool, link_values: Option<&mut Vec4>, b: bool) {
    *enabled = b; *disabled = !b;
    if let Some(v) = link_values { v.x = 0.0; v.y = 0.0; v.z = 0.0; v.w = 0.0; }
}
/// 009d9510: if arg == 0 use owner default; iterate entries from last to first,
/// calling the handler seam; stop when result.done becomes true.
pub struct DispatchEntry { pub handler: usize, pub data: usize }
pub fn f_009d9510(entries: &[DispatchEntry], owner_default: usize, arg: usize, handle: &mut dyn FnMut(usize, usize, usize) -> bool) {
    let arg = if arg == 0 { owner_default } else { arg };
    for i in (0..entries.len()).rev() { let e = &entries[i]; if handle(e.handler, e.data, arg) { break; } }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test] fn small_literals() {
        let mut v = Vec4::new(0.0, 0.0, 0.0, 0.0); f_009c08e0(&mut v, &Vec4::new(1.0, 2.0, 3.0, 4.0), 9.0); assert_eq!(v, Vec4::new(1.0, 2.0, 3.0, 9.0));
        assert_eq!(f_009d4ae0(&[0.0, 1.0, 2.0, 3.0, 4.0, 5.0], 3, 1, 1), 4.0);
        let mut o = Obj5000 { w6: 0, ac: 0, vt: 0 }; f_009d5000(Some(&mut o), 55); assert_eq!((o.w6, o.ac, o.vt), (1, 0xe, 55)); f_009d5000(None, 55);
        let mut g = Obj6320 { vptr: 0, unk06: 0, tail: [9, 9, 9] }; f_009d6320(&mut g, 3); assert_eq!(g.tail, [0, 0, 0x8000_0000]);
    }
    #[test] fn matrix_apply() { let mut o = MatObj { m: [[1.0, 0.0, 0.0], [0.0, 2.0, 0.0], [0.0, 0.0, 3.0]], v: Vec4::new(4.0, 5.0, 6.0, 7.0), p: Vec4::new(0.0, 0.0, 0.0, 0.0), r: [9.0; 4] }; f_009cafa0(&mut o); assert_eq!(o.r, [4.0, 10.0, 18.0, 0.0]); assert_eq!(o.p, o.v); }
    #[test] fn dispatch_reverse_and_break() {
        let es = vec![DispatchEntry { handler: 1, data: 10 }, DispatchEntry { handler: 2, data: 20 }, DispatchEntry { handler: 3, data: 30 }];
        let mut order: Vec<usize> = Vec::new();
        f_009d9510(&es, 99, 0, &mut |h, _d, a| { assert_eq!(a, 99); order.push(h); h == 2 });
        assert_eq!(order, vec![3, 2]);
    }
    #[test] fn scheme_and_copy() {
        let mut o = SchemeOwner { commands: vec![], linear: false, angular: false };
        f_009df400(&mut o); f_009df440(&mut o); f_009df5c0(&mut o);
        assert_eq!(o.commands, vec![10, 11, 0]); assert!(o.linear && o.angular);
        let mut vals = vec![Vec4::new(0.0, 0.0, 0.0, 0.0); 4];
        f_009ddd20(&mut vals, 1, 2, &[Vec4::new(1.0, 1.0, 1.0, 1.0), Vec4::new(2.0, 2.0, 2.0, 2.0)]);
        assert_eq!(vals[1].x, 1.0); assert_eq!(vals[2].x, 2.0); assert_eq!(vals[0].x, 0.0);
    }
    #[test] fn angle_index() {
        let table = [0, 1, 2];
        let mut vecs = vec![Vec4::new(0.0, 0.0, 0.0, 0.0); 16];
        vecs[9] = Vec4::new(1.0, 0.0, 0.0, 0.0); vecs[5] = Vec4::new(2.0, 0.0, 0.0, 0.0); vecs[8] = Vec4::new(3.0, 0.0, 0.0, 0.0);
        // index 0: first=table[0]=0, second=table[1]=1; left=vecs[9], middle=vecs[5]: dot=2; secondDot=vecs[8].dot=6
        let r = f_009ddc20(0, &vecs, &table, &mut |a, b| a * 100.0 + b);
        assert_eq!(r, 206.0);
    }
}
/// 009d5050 / 009d5070: derived-class constructors with empty bodies (base-ctor seam only).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct EmptyDerived { pub x: i32 }
pub fn f_009d5050(x: i32) -> EmptyDerived { EmptyDerived { x } }
pub fn f_009d5070(x: i32) -> EmptyDerived { EmptyDerived { x } }
