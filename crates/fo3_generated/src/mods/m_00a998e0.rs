pub fn g00a998e0_m_FUN_00a998e0_0(env: &mut Env, this_: u32, pObject: u32) -> bool {
    let mut pExtra: u32 = 0;
    let mut i: u32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 5 } else { 1 };
    }
    4 => {
    return false;
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<i32>(env.fix::<u32>(this_ + 16) + ((i as u32) * 4)) as i32) != (env.fix::<i32>(env.fix::<u32>(pExtra + 16) + ((i as u32) * 4)) as i32)) { 4 } else { 2 };
    }
    6 => {
    let __t2 = (0 as u32);
    i = __t2;
    __pc = 3;
    }
    7 => {
    __pc = if (env.fix::<u32>(this_ + 16) != PTR_NULL) { 6 } else { 1 };
    }
    8 => {
    return false;
    __pc = 7;
    }
    9 => {
    __pc = if ((!(env.fix::<u32>(this_ + 16) != PTR_NULL)) && (env.fix::<u32>(pExtra + 16) != PTR_NULL)) { 8 } else { 7 };
    }
    10 => {
    return false;
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<u32>(this_ + 16) != PTR_NULL) && (!(env.fix::<u32>(pExtra + 16) != PTR_NULL))) { 10 } else { 9 };
    }
    12 => {
    return false;
    __pc = 11;
    }
    13 => {
    __pc = if ((env.fix::<u32>(this_ + 12) as u32) != (env.fix::<u32>(pExtra + 12) as u32)) { 12 } else { 11 };
    }
    14 => {
    return false;
    __pc = 13;
    }
    15 => {
    __pc = if (!(pExtra != PTR_NULL)) { 14 } else { 13 };
    }
    16 => {
    __pc = 15;
    }
    17 => {
    pExtra = pObject;
    __pc = 16;
    }
    _ => { break; }
    }
    }
    return false;
}
