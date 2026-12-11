pub fn g00825c40_m_UpdateControllerChain_0(env: &mut Env, this_: u32, UpdateData: u32) -> () {
    let mut pkControl: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (pkControl != PTR_NULL) { 3 } else { 0 };
    }
    2 => {
    let __t1 = env.fix::<u32>(pkControl + 48);
    pkControl = __t1;
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    pkControl = env.fix::<u32>(this_ + 12);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00825c40_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
