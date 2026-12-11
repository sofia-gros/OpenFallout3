pub fn g00cb7460_m_FUN_00cb7460_0(env: &mut Env, this_: u32, value: i32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 512;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>((this_ as u32));
    __pc = 1;
    }
    3 => {
    __pc = if ((((value as i32) + (1 as i32)) as i32) == (env.fix::<i32>((env.ptr_add((this_ as u32), (8 as i64)) as u32)) as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
