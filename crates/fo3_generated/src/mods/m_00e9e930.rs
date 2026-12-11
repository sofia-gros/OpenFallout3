pub fn g00e9e930_m_FUN_00e9e930_0(env: &mut Env, this_: u32, a1: u32, a2: u32) -> () {
    let mut i: u32 = 0;
    let mut obj: u32 = 0;
    let mut arg: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (env.fix::<u16>(this_ + 14) as u32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    arg = env.fix::<u32>(env.fix::<u32>(a1 + 8) + ((i as u32) * 4));
    __pc = 3;
    }
    5 => {
    obj = env.fix::<u32>(env.fix::<u32>(this_ + 8) + ((i as u32) * 4));
    __pc = 4;
    }
    6 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00e9e930_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
