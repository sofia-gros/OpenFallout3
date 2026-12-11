pub fn g00dabe90_m_FUN_00dabe90_0(env: &mut Env, this_: u32, arg0: bool) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (this_ != PTR_NULL) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00dabe90_vdisp_1(env: &mut Env, obj: u32, a0: bool) -> () {
    let __v = env.fix::<u32>(obj);
    if __v == 0x00e85fac {
        return g00dabe90_m_FUN_00dabe90_0(env, obj, a0);
    }
    ()
}
