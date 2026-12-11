pub fn g0090f1f0_m_FUN_0090f1f0_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<i8>(this_ + 4) as i32) == (0 as i32));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}
