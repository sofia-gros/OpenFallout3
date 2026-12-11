pub fn g0079e420_m_FUN_0079e420_0(env: &mut Env, this_: u32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((!(env.fix::<u32>(this_ + 336) != PTR_NULL)) && (env.fix::<u32>(this_ + 332) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
