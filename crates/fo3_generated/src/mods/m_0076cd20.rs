pub fn g0076cd20_m_FUN_0076cd20_0(env: &mut Env, this_: u32, f: bool) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(this_ + 416);
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(this_ + 1512);
    __pc = 1;
    }
    3 => {
    __pc = if f { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
