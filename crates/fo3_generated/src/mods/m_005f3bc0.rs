pub fn g005f3bc0_m_Reset_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.obj_base(1, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g005f3bc0_m_FUN_005f3bc0_0(env: &mut Env, this_: u32, abFree: bool) -> () {
    let mut pEntry: u32 = 0;
    let mut uiCount: u32 = 0;
    let mut __pc: u32 = 12;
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
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if abFree { 4 } else { 1 };
    }
    6 => {
    __pc = if ((uiCount as u32) > (0 as u32)) { 9 } else { 5 };
    }
    7 => {
    uiCount = ((uiCount) - 1);
    __pc = 6;
    }
    8 => {
    pEntry = env.ptr_add(pEntry, 84);
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    uiCount = env.fix::<u32>(this_ + 8);
    __pc = 6;
    }
    11 => {
    pEntry = (env.fix::<u32>(this_ + 4) as u32);
    __pc = 10;
    }
    12 => {
    __pc = if (env.fix::<u32>(this_ + 4) != PTR_NULL) { 11 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g005f3bc0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
