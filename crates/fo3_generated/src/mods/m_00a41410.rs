pub fn g00a41410_m_DispatchByKey_0(env: &mut Env, this_: u32, a1: u32) -> () {
    let mut i: u32 = 0;
    let mut e: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (env.fix::<u16>(this_ + 10) as u32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if ((env.fix::<u32>(e + 0) as u32) == (env.fix::<u32>(a1 + 8) as u32)) { 3 } else { 1 };
    }
    5 => {
    e = env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((i as u32) * 4));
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

pub fn g00a41410_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
