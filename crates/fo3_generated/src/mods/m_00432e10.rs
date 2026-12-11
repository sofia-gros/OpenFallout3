pub fn g00432e10_m_FUN_00432e10_0(env: &mut Env, this_: u32) -> i32 {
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
    __pc = if ((env.fix::<i8>(this_ + 81) != 0) || (env.fix::<i8>(this_ + 82) != 0)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
