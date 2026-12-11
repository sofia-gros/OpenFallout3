pub fn g00a9ba90_m_StaticKeyB5542_2(env: &mut Env, this_: u32, v: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (v as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a9ba90_m_FUN_00a9ba90_0(env: &mut Env, this_: u32, idx: u32, apRefStub: u32) -> () {
    let key: u32 = env.alloc(4);
    let mut slot: u32 = 0;
    let mut old: u32 = 0;
    let mut pNew: u32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (pNew != 0) { 1 } else { 0 };
    }
    3 => {
    let __t1 = pNew;
    env.set_fix::<u32>(slot, __t1);
    __pc = 2;
    }
    4 => {
    pNew = env.fix::<u32>(apRefStub);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if ((({ let __v = env.fix::<i32>(((old + 4) as u32)) - 1; env.set_fix::<i32>(((old + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 5 } else { 4 };
    }
    7 => {
    __pc = if (old != 0) { 6 } else { 4 };
    }
    8 => {
    __pc = if (old != env.fix::<u32>(apRefStub)) { 7 } else { 0 };
    }
    9 => {
    old = env.fix::<u32>(slot);
    __pc = 8;
    }
    10 => {
    slot = (env.fix::<u32>(this_ + 4) + ((idx as u32) * 4));
    __pc = 9;
    }
    11 => {
    let __t2 = env.fix::<u16>(this_ + 12);
    env.set_fix::<u16>(this_ + 12, ((__t2) + 1));
    __pc = 10;
    }
    12 => {
    __pc = if (((env.fix::<u32>(apRefStub) as u32) as u32) == (env.fix::<u32>(key + 0) as u32)) { 10 } else { 11 };
    }
    13 => {
    let __t3 = (((idx as u32) + (1 as u32)) as u16);
    env.set_fix::<u16>(this_ + 10, __t3);
    __pc = 12;
    }
    14 => {
    let __t4 = env.fix::<u16>(this_ + 12);
    env.set_fix::<u16>(this_ + 12, ((__t4) + 1));
    __pc = 10;
    }
    15 => {
    __pc = if (((env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((idx as u32) * 4)) as u32) as u32) == (env.fix::<u32>(key + 0) as u32)) { 14 } else { 10 };
    }
    16 => {
    let __t5 = env.fix::<u16>(this_ + 12);
    env.set_fix::<u16>(this_ + 12, ((__t5) - 1));
    __pc = 10;
    }
    17 => {
    __pc = if (((env.fix::<u32>(env.fix::<u32>(this_ + 4) + ((idx as u32) * 4)) as u32) as u32) != (env.fix::<u32>(key + 0) as u32)) { 16 } else { 10 };
    }
    18 => {
    __pc = if (((env.fix::<u32>(apRefStub) as u32) as u32) != (env.fix::<u32>(key + 0) as u32)) { 15 } else { 17 };
    }
    19 => {
    __pc = if ((idx as u32) >= (env.fix::<u16>(this_ + 10) as u32)) { 13 } else { 18 };
    }
    20 => {
    g00a9ba90_m_StaticKeyB5542_2(env, key, 0);
    __pc = 19;
    }
    _ => { break; }
    }
    }
}

pub fn g00a9ba90_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
