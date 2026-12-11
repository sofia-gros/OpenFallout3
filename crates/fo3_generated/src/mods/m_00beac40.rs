pub fn g00beac40_m_FUN_00beac40_0(env: &mut Env, this_: u32) -> bool {
    let mut pkChild: u32 = 0;
    let mut bFound: bool = false;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((bFound as i32) == (0 as i32));
    __pc = 0;
    }
    2 => {
    __pc = if ((!bFound) && (pkChild != PTR_NULL)) { 4 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(pkChild + 24);
    pkChild = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = (((bFound as i32) | (((if (((env.fix::<u8>(pkChild + 48) as i32) & (1 as i32)) != 0) { 1 } else { 0 }) as u8) as i32)) != 0);
    bFound = __t2;
    __pc = 3;
    }
    5 => {
    bFound = false;
    __pc = 2;
    }
    6 => {
    pkChild = env.fix::<u32>(this_ + 44);
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}
