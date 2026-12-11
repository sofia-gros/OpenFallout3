pub fn g00bd88b0_m_FUN_00bd88b0_0(env: &mut Env, this_: u32, value: u16) -> () {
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
    let __t1 = value;
    env.set_fix::<u16>(this_ + 30, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00bd88b0_vdisp_1(env: &mut Env, obj: u32, a0: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
