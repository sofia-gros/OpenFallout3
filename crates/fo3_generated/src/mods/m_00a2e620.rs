pub fn g00a2e620_m_FUN_00a2e620_0(env: &mut Env, this_: u32) -> () {
    let mut i: u16 = 0;
    let mut p: u32 = 0;
    let mut pp: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u16);
    env.set_fix::<u16>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u16);
    env.set_fix::<u16>(this_ + 10, __t2);
    __pc = 1;
    }
    3 => {
    i = ((i) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as u16) < (env.fix::<u16>(this_ + 10) as u16)) { 10 } else { 2 };
    }
    5 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(pp, __t3);
    __pc = 3;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = if ((({ let __v = env.fix::<i32>(((p + 4) as u32)) - 1; env.set_fix::<i32>(((p + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 6 } else { 5 };
    }
    8 => {
    __pc = if (p != PTR_NULL) { 7 } else { 3 };
    }
    9 => {
    pp = (env.fix::<u32>(this_ + 4) + ((i as u32) * 4));
    __pc = 8;
    }
    10 => {
    p = env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((i as u32) * 4));
    __pc = 9;
    }
    11 => {
    i = (0 as u16);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00a2e620_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
