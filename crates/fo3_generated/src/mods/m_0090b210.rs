pub fn g0090b210_m_FUN_0090b210_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<u16>(this_ + 156) as i32) + (env.fix::<i32>(this_ + 164) as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
