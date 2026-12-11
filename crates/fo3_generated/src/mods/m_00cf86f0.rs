pub fn g00cf86f0_m_IsFieldEqual_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return 1;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>((env.ptr_add((this_ as u32), (20 as i64)) as u32)) as f64) == (env.fix::<f32>((env.ptr_add((this_ as u32), (32 as i64)) as u32)) as f64)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
