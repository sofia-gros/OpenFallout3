pub fn g007650b0_m_FUN_007650b0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(env.fix::<u32>(this_ + 96) + 40);
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 96) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
