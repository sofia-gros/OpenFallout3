pub fn g00ead1e0_m_FUN_00ead1e0_0(env: &mut Env, this_: u32) -> () {
    let mut geometry: u32 = 0;
    let mut count: u16 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u16>(env.fix::<u32>(geometry + 184) + 64);
    env.set_fix::<u16>(this_ + 76, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as u8);
    env.set_fix::<u8>(this_ + 72, __t2);
    __pc = 1;
    }
    3 => {
    let __t3: u32 = env.alloc(12);
    let __t4 = __t3;
    env.set_fix::<u32>(this_ + 64, __t4);
    __pc = 2;
    }
    4 => {
    let __t5 = count;
    env.set_fix::<u16>(this_ + 74, __t5);
    __pc = 3;
    }
    5 => {
    __pc = if ((count as i32) != (0 as i32)) { 4 } else { 0 };
    }
    6 => {
    count = env.fix::<u16>(env.fix::<u32>(geometry + 184) + 8);
    __pc = 5;
    }
    7 => {
    __pc = if ((geometry != PTR_NULL) && (!(env.fix::<u32>(this_ + 64) != PTR_NULL))) { 6 } else { 0 };
    }
    8 => {
    geometry = g00ead1e0_vdisp_1(env, env.fix::<u32>(this_ + 8));
    __pc = 7;
    }
    9 => {
    __pc = if (env.fix::<u32>(this_ + 8) != PTR_NULL) { 8 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00ead1e0_vdisp_1(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
