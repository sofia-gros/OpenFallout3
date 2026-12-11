pub fn g00c47530_m_CallVirtual35_0(env: &mut Env, this_: u32, aiValue: i32) -> () {
    let mut pTarget: u32 = 0;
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
    pTarget = env.fix::<u32>(this_ + 172);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00c47530_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
