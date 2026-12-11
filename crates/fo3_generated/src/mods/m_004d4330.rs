pub fn g004d4330_m_FUN_004d4330_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 4) as u32)) { 7 } else { 1 };
    }
    4 => {
    __pc = if (node != PTR_NULL) { 6 } else { 2 };
    }
    5 => {
    let __t2 = env.fix::<u32>(node + 4);
    node = __t2;
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    node = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4));
    __pc = 4;
    }
    8 => {
    i = (0 as u32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g004d4330_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
