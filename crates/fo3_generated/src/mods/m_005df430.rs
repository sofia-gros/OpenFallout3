pub fn g005df430_m_FUN_005df430_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let mut lvl: u16 = 0;
    let mut node: u32 = 0;
    let mut k: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    k = ((k) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((k as u32) < (env.fix::<u32>(env.fix::<u32>(this_ + 8) + 56) as u32)) { 7 } else { 0 };
    }
    3 => {
    let __t1 = ((((env.fix::<u32>(node + 12) as u32) & (1048561 as u32)) as u32) | (((lvl as i32) << ((13) as u32)) as u32));
    env.set_fix::<u32>(node + 12, __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = (7 as u16);
    lvl = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((lvl as i32) > (7 as i32)) { 4 } else { 3 };
    }
    6 => {
    lvl = (((((((env.fix::<u32>(node + 12) as u32) >> ((13) as u32)) as u32) & (7 as u32)) as u32) + (1 as u32)) as u16);
    __pc = 5;
    }
    7 => {
    node = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 60) + ((env.fix::<u16>((env.fix::<u32>(env.fix::<u32>(this_ + 8) + 52) + ((k as u32) * 12)) + 0) as u32) * 16));
    __pc = 6;
    }
    8 => {
    k = (0 as u32);
    __pc = 2;
    }
    9 => {
    i = ((i) + 1);
    __pc = 10;
    }
    10 => {
    __pc = if ((i as u32) < (((env.fix::<u32>(env.fix::<u32>(this_ + 8) + 24) as u32) + (env.fix::<u32>(env.fix::<u32>(this_ + 8) + 28) as u32)) as u32)) { 15 } else { 8 };
    }
    11 => {
    let __t3 = ((((env.fix::<u32>(node + 12) as u32) & (1048561 as u32)) as u32) | (((lvl as i32) << ((13) as u32)) as u32));
    env.set_fix::<u32>(node + 12, __t3);
    __pc = 9;
    }
    12 => {
    let __t4 = (7 as u16);
    lvl = __t4;
    __pc = 11;
    }
    13 => {
    __pc = if ((lvl as i32) > (7 as i32)) { 12 } else { 11 };
    }
    14 => {
    node = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 60) + (((i as u16) as u32) * 16));
    __pc = 13;
    }
    15 => {
    lvl = (((env.fix::<u16>(this_ + 68) as i32) + (1 as i32)) as u16);
    __pc = 14;
    }
    16 => {
    i = env.fix::<u32>(env.fix::<u32>(this_ + 8) + 24);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
