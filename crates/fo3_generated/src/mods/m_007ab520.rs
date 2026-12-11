pub fn g007ab520_m_FUN_007ab520_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(env.fix::<u32>(this_ + 4) + 192);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
