pub fn g00baf5b0_fn_0(env: &mut Env, mut pDest: u32, pEnd: u32, pSrc: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (pDest != pEnd) { 3 } else { 0 };
    }
    2 => {
    let __t1 = pDest;
    pDest = env.ptr_add(__t1, 2);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u16>(pSrc);
    env.set_fix::<u16>(pDest, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
