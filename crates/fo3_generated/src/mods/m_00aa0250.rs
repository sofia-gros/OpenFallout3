pub fn g00aa0250_m_FUN_00aa0250_0(env: &mut Env, this_: u32, key: u32) -> bool {
    let mut value: u32 = 0;
    let mut link: u32 = 0;
    let mut node: u32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    let __t3 = env.fix::<u32>(node + 0);
    node = __t3;
    __pc = 3;
    }
    3 => {
    __pc = if (node != 0) { 9 } else { 1 };
    }
    4 => {
    let __t1 = (node + 0);
    link = __t1;
    __pc = 2;
    }
    5 => {
    return true;
    __pc = 4;
    }
    6 => {
    env.set_fix::<u32>(this_ + 12, ((env.fix::<u32>(this_ + 12)) - 1));
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    let __t2 = env.fix::<u32>(node + 0);
    env.set_fix::<u32>(link, __t2);
    __pc = 7;
    }
    9 => {
    __pc = if ((value as u32) == (env.fix::<u32>(node + 4) as u32)) { 8 } else { 4 };
    }
    10 => {
    let __t4 = env.fix::<u32>(node + 0);
    node = __t4;
    __pc = 3;
    }
    11 => {
    let __t5 = (node + 0);
    link = __t5;
    __pc = 10;
    }
    12 => {
    return true;
    __pc = 11;
    }
    13 => {
    env.set_fix::<u32>(this_ + 12, ((env.fix::<u32>(this_ + 12)) - 1));
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    let __t6 = env.fix::<u32>(node + 0);
    env.set_fix::<u32>(link, __t6);
    __pc = 14;
    }
    16 => {
    __pc = if ((value as u32) == (env.fix::<u32>(node + 4) as u32)) { 15 } else { 11 };
    }
    17 => {
    __pc = if (node != 0) { 16 } else { 1 };
    }
    18 => {
    node = env.fix::<u32>(link);
    __pc = 17;
    }
    19 => {
    link = (env.fix::<u32>(this_ + 8) + ((((value as u32) % (env.fix::<u32>(this_ + 4) as u32)) as u32) * 4));
    __pc = 18;
    }
    20 => {
    value = env.fix::<u32>(key);
    __pc = 19;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00aa0250_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
