pub fn g0051dfb0_m_FUN_0051dfb0_0(env: &mut Env, this_: u32, param_2: i32) -> i32 {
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
    __pc = if (((((env.fix::<i32>((env.ptr_add((this_ as u32), (68 as i64)) as u32)) as i32) == (param_2 as i32)) || ((env.fix::<i32>((env.ptr_add((this_ as u32), (72 as i64)) as u32)) as i32) == (param_2 as i32))) || ((env.fix::<i32>((env.ptr_add((this_ as u32), (76 as i64)) as u32)) as i32) == (param_2 as i32))) || ((env.fix::<i32>((env.ptr_add((this_ as u32), (80 as i64)) as u32)) as i32) == (param_2 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
