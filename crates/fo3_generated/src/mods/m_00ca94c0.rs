pub fn g00ca94c0_m_FUN_00ca94c0_0(env: &mut Env, this_: u32, arg: u32) -> i32 {
    let mut self_: u32 = 0;
    let ctx: u32 = env.alloc(12);
    let mut i: i32 = 0;
    let mut slot: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.fix::<u32>(ctx + 8) as i32);
    __pc = 0;
    }
    2 => {
    i = ((i) - 1);
    __pc = if ((((i) - 1) as i32) >= (0 as i32)) { 5 } else { 1 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    slot = (env.fix::<u32>(self_ + 128) + ((i as u32) * 4));
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(env.fix::<u32>(self_ + 128) + ((i as u32) * 4)) != PTR_NULL) { 4 } else { 2 };
    }
    6 => {
    __pc = if ((i as i32) >= (0 as i32)) { 5 } else { 1 };
    }
    7 => {
    i = ((env.fix::<i32>(self_ + 132) as i32) - (1 as i32));
    __pc = 6;
    }
    8 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(ctx + 8, __t1);
    __pc = 7;
    }
    9 => {
    let __t2 = arg;
    env.set_fix::<u32>(ctx + 4, __t2);
    __pc = 8;
    }
    10 => {
    let __t3 = (this_ as u32);
    env.set_fix::<u32>(ctx + 0, __t3);
    __pc = 9;
    }
    11 => {
    __pc = 10;
    }
    12 => {
    self_ = (this_ as u32);
    __pc = 11;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00ca94c0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
