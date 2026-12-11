pub fn g00421fb0_m_FUN_00409e90_1(env: &mut Env, this_: u32, value: u8) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = value;
    env.set_fix::<u8>(this_ + 4, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00421fb0_m_Buffer_2(env: &mut Env, this_: u32, reserve: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = reserve;
    env.set_fix::<u32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = g00421fb0_vdisp_3(env, this_, reserve);
    env.set_fix::<u32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if (reserve != 0) { 2 } else { 0 };
    }
    4 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t5);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}

pub fn g00421fb0_m_FUN_00421fb0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    g00421fb0_m_FUN_00409e90_1(env, this_, (69 as u8));
    g00421fb0_m_Buffer_2(env, (this_ + 12), (0 as u32));
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g00421fb0_vdisp_3(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
