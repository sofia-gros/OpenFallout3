pub fn g00dcc5a0_m_FUN_00dcc5a0_0(env: &mut Env, this_: u32, arg: i32) -> u32 {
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

pub fn g00dcc5a0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
