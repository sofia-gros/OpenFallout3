pub fn g00bea6d0_m_FUN_00bea6d0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(this_ + 0);
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(this_ + 12);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(this_ + 12) as i32) != (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
