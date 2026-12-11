pub fn g00ab70d0_m_FUN_00ab70d0_0(env: &mut Env, this_: u32) -> bool {
    let mut count: u32 = 0;
    let mut i: u32 = 0;
    let mut item3: u32 = 0;
    let mut __pc: u32 = 9;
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
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (count as u32)) { 7 } else { 1 };
    }
    4 => {
    return true;
    __pc = 2;
    }
    5 => {
    __pc = if (((g00ab70d0_vdisp_1(env, env.fix::<u32>(item3 + 184)) as i32) as i32) > (0 as i32)) { 4 } else { 2 };
    }
    6 => {
    __pc = if (item3 != PTR_NULL) { 5 } else { 2 };
    }
    7 => {
    item3 = env.fix::<u32>(env.fix::<u32>(this_ + 208) + ((i as u32) * 4));
    __pc = 6;
    }
    8 => {
    i = (0 as u32);
    __pc = 3;
    }
    9 => {
    count = (env.fix::<u16>(this_ + 214) as u32);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00ab70d0_vdisp_1(env: &mut Env, obj: u32) -> u16 {
    let __v = env.fix::<u32>(obj);

    0
}
