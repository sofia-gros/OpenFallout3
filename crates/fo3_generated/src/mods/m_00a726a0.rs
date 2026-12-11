pub fn g00a726a0_m_FUN_00a726a0_0(env: &mut Env, this_: u32, uiIndex: u32, ItemUpdateArray: u32, uiStart: u32, pvData: u32, usFormat: u16, uiStride: u32, uiElapsedMilliseconds: u32) -> bool {
    let mut kEntry: u32 = 0;
    let mut __pc: u32 = 14;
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
    let __t1 = ((usFormat as u32) * (uiStride as u32));
    env.set_fix::<u32>(kEntry + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = uiStride;
    env.set_fix::<u32>(kEntry + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = uiStart;
    env.set_fix::<u32>(kEntry + 24, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = uiElapsedMilliseconds;
    env.set_fix::<u32>(kEntry + 16, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = ItemUpdateArray;
    env.set_fix::<u32>(kEntry + 20, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = pvData;
    env.set_fix::<u32>(kEntry + 4, __t6);
    __pc = 6;
    }
    8 => {
    kEntry = (env.fix::<u32>(this_ + 20) + ((uiIndex as u32) * 28));
    __pc = 7;
    }
    9 => {
    return false;
    __pc = 8;
    }
    10 => {
    __pc = if ((ItemUpdateArray as u32) > (env.fix::<u16>(this_ + 38) as u32)) { 9 } else { 8 };
    }
    11 => {
    return false;
    __pc = 10;
    }
    12 => {
    __pc = if (((uiIndex as u32) >= (env.fix::<u32>(this_ + 16) as u32)) || (!(env.fix::<u32>(this_ + 20) != PTR_NULL))) { 11 } else { 10 };
    }
    13 => {
    return false;
    __pc = 12;
    }
    14 => {
    __pc = if ((usFormat as u16) != (env.fix::<u16>(this_ + 12) as u16)) { 13 } else { 12 };
    }
    _ => { break; }
    }
    }
    return false;
}
