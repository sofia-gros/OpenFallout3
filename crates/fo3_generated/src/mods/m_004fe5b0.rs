pub fn g004fe5b0_m_FUN_004fe5b0_0(env: &mut Env, this_: u32, other: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 128, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    let __t2 = other;
    env.set_fix::<u32>(this_ + 128, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (this_ == other) { 2 } else { 4 };
    }
    _ => { break; }
    }
    }
}

pub fn g004fe5b0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g004fe5b0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
