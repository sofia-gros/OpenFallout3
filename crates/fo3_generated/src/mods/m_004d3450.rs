pub fn g004d3450_m_FUN_004d3450_0(env: &mut Env, this_: u32) -> i32 {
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
    return env.fix::<i32>(env.fix::<u32>(this_ + 68) + 4);
    __pc = 1;
    }
    3 => {
    __pc = if ((!(((env.fix::<u32>(this_ + 36) as u32) & (1 as u32)) != 0)) && (env.fix::<u32>(this_ + 68) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
