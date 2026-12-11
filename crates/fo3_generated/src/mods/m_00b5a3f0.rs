pub fn g00b5a3f0_m_FUN_00b5a3f0_0(env: &mut Env, this_: u32) -> i32 {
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
    __pc = if (((env.fix::<f32>((env.ptr_add((this_ as u32), (108 as i64)) as u32)) as f64) > (0.0f32 as f64)) && (env.g::<i8>(9) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
