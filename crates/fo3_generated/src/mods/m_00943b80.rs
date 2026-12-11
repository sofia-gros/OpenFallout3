pub fn g00943b80_m_FUN_00943b80_0(env: &mut Env, this_: u32, p: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00943b80_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
