pub fn g00ba13e0_m_FUN_00ba13e0_0(env: &mut Env, this_: u32) -> f32 {
    let mut p: u32 = 0;
    let mut q: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0.0f32;
    __pc = 0;
    }
    2 => {
    return env.fix::<f32>((env.ptr_add((q as u32), (28 as i64)) as u32));
    __pc = 1;
    }
    3 => {
    __pc = if (q != 0) { 2 } else { 1 };
    }
    4 => {
    q = env.fix::<u32>((env.ptr_add((p as u32), (92 as i64)) as u32));
    __pc = 3;
    }
    5 => {
    __pc = if (p != 0) { 4 } else { 1 };
    }
    6 => {
    p = env.fix::<u32>((env.ptr_add((this_ as u32), (0 as i64)) as u32));
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
