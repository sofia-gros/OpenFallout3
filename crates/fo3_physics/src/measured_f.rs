// Module F: generic constraint scheme interpreter (split from module D
// for the 400-line module rule).
use crate::measured_a::Vec4;

// --- 0x009ddf50: generic constraint scheme interpreter.
// Local input copy; state count starts 0. Loop: read opcode, dispatch,
// then advance the command pointer by one (handlers may also advance).
// factor is a float/uint union: case 22 multiplies the float view by
// data.x, case 23 restores the bits from the ORIGINAL input.
pub struct InterpState { pub pivot_a: Vec4, pub pivot_b: Vec4,
    pub axes: [Vec4; 3], pub count: i32 }
pub struct InterpInput { pub rot_a: [Vec4; 3], pub rot_b: [Vec4; 3],
    pub trans_a: Vec4, pub trans_b: Vec4, pub factor_bits: u32 }
pub fn interpret(commands: &[i32], data: &[Vec4], modifiers: &[u32], input: &InterpInput,
                 basis: &mut dyn FnMut(u8, &[Vec4]),
                 basis_from_transform: &mut dyn FnMut(u8),
                 handler: &mut dyn FnMut(i32, &mut InterpState, &mut usize, &mut usize),
                 apply_modifier: &mut dyn FnMut(u32, &mut InterpState, i32)) -> (InterpState, u32) {
    let mut st = InterpState { pivot_a: Vec4::default(), pivot_b: Vec4::default(),
        axes: [Vec4::default(); 3], count: 0 };
    let mut factor_bits = input.factor_bits;
    let mut cpos = 0usize;
    let mut dpos = 0usize;
    let mut mpos = 0usize;
    let rotated = |cols: &[Vec4; 3], v: &Vec4| Vec4 {
        x: cols[0].x * v.x + cols[1].x * v.y + cols[2].x * v.z,
        y: cols[0].y * v.x + cols[1].y * v.y + cols[2].y * v.z,
        z: cols[0].z * v.x + cols[1].z * v.y + cols[2].z * v.z, w: 0.0 };
    let xformed = |cols: &[Vec4; 3], t: &Vec4, v: &Vec4| {
        let r = rotated(cols, v);
        Vec4 { x: r.x + t.x, y: r.y + t.y, z: r.z + t.z, w: 0.0 } };
    loop {
        let op = commands[cpos];
        match op {
            0 => return (st, factor_bits),
            3 => { cpos += 1; let idx = commands[cpos] as usize;
                   st.axes[idx] = rotated(&input.rot_a, &data[dpos]); dpos += 1; }
            4 => { cpos += 1; let idx = commands[cpos] as usize;
                   st.axes[idx] = rotated(&input.rot_b, &data[dpos]); dpos += 1; }
            5 => { cpos += 1; let idx = commands[cpos] as usize;
                   st.axes[idx] = data[dpos]; dpos += 1; }
            6 | 7 | 12 | 13 | 14 | 15 | 16 | 17 | 18 | 19 | 20 | 21 => {
                handler(op, &mut st, &mut cpos, &mut dpos);
            }
            8 => { let m = [data[dpos], data[dpos + 1], data[dpos + 2]]; dpos += 3; basis(0, &m); }
            9 => { let m = [data[dpos], data[dpos + 1], data[dpos + 2]]; dpos += 3; basis(1, &m); }
            10 => basis_from_transform(0),
            11 => basis_from_transform(1),
            1 => { st.pivot_a = xformed(&input.rot_a, &input.trans_a, &data[dpos]); dpos += 1; }
            2 => { st.pivot_b = xformed(&input.rot_b, &input.trans_b, &data[dpos]); dpos += 1; }
            22 => { let scale = data[dpos].x; dpos += 1;
                    factor_bits = (f32::from_bits(factor_bits) * scale).to_bits(); }
            23 => { factor_bits = input.factor_bits; }
            24 => { let m = modifiers[mpos]; mpos += 1; cpos += 1;
                    apply_modifier(m, &mut st, commands[cpos]); }
            _ => {}
        }
        cpos += 1;
    }
}
