pub fn g00a3f930_m_IncRefCount_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00a3f930_m_DecRefCount_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((({ let __v = env.fix::<i32>((((this_ + 4) as u32) as u32)) - 1; env.set_fix::<i32>((((this_ + 4) as u32) as u32), __v); __v }) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a3f930_m_FUN_00a3f930_0(env: &mut Env, this_: u32, pkData: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u16);
    env.set_fix::<u16>(this_ + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u16);
    env.set_fix::<u16>(this_ + 52, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u16);
    env.set_fix::<u16>(this_ + 50, __t3);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (pkData != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    let __t4 = pkData;
    env.set_fix::<u32>(this_ + 44, __t4);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if (env.fix::<u32>(this_ + 44) != PTR_NULL) { 7 } else { 6 };
    }
    9 => {
    __pc = if (env.fix::<u32>(this_ + 44) != pkData) { 8 } else { 3 };
    }
    _ => { break; }
    }
    }
}

pub fn g00a3f930_vdisp_3(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
