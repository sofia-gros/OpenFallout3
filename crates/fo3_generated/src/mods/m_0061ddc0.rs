pub fn g0061ddc0_fn_0(env: &mut Env) -> bool {
    let mut pMgr: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((pMgr != 0) && ((env.fix::<bool>(pMgr + 432) as i32) != (0 as i32)));
    __pc = 0;
    }
    2 => {
    pMgr = env.gptr(254);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}
