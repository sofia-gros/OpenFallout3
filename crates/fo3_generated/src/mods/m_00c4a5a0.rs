pub fn g00c4a5a0_m_FUN_00c4a5a0_0(env: &mut Env, this_: u32, mut uiCapacity: u32, b: u32) -> () {
    let mut i: u32 = 0;
    let mut p: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = b;
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (b as u32)) { 4 } else { 1 };
    }
    4 => {
    p = (((env.fix::<u32>(this_ + 4) as u32) + ((((i as u32) * (12 as u32)) as u32) * 1)) as u32);
    __pc = 2;
    }
    5 => {
    i = (0 as u32);
    __pc = 3;
    }
    6 => {
    __pc = if ((b as u32) > (0 as u32)) { 5 } else { 0 };
    }
    7 => {
    let __t2 = uiCapacity;
    env.set_fix::<u32>(this_ + 12, __t2);
    __pc = 6;
    }
    8 => {
    let __t3 = g00c4a5a0_vdisp_1(env, this_, uiCapacity);
    env.set_fix::<u32>(this_ + 4, __t3);
    __pc = 7;
    }
    9 => {
    __pc = if ((uiCapacity as u32) > (0 as u32)) { 8 } else { 6 };
    }
    10 => {
    let __t4 = b;
    uiCapacity = __t4;
    __pc = 9;
    }
    11 => {
    __pc = if ((b as u32) > (uiCapacity as u32)) { 10 } else { 9 };
    }
    12 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t5);
    __pc = 11;
    }
    13 => {
    let __t6 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t6);
    __pc = 12;
    }
    14 => {
    let __t7 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t7);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}

pub fn g00c4a5a0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
