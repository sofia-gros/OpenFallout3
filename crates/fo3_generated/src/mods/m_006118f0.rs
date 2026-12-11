pub fn g006118f0_m_FUN_006118f0_0(env: &mut Env, this_: u32) -> () {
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
    let __t1 = (1 as u8);
    env.set_fix::<u8>(this_ + 52, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g006118f0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
