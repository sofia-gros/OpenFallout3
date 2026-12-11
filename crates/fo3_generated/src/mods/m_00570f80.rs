pub fn g00570f80_m_FUN_00570f80_0(env: &mut Env, this_: u32, key: u32) -> bool {
    let mut p: u32 = 0;
    let mut __pc: u32 = 6;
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
    let __t1 = env.fix::<u32>(p + 4);
    p = __t1;
    __pc = 3;
    }
    3 => {
    __pc = if (p != PTR_NULL) { 5 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<u32>(p + 12) as u32) == (key as u32)) { 4 } else { 2 };
    }
    6 => {
    p = env.fix::<u32>(this_ + 4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
