pub fn g00cc1cf0_m_FNV_TCtrlPtr_2(env: &mut Env, this_: u32, object: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    let __t1 = object;
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00cc1cf0_m_FUN_00cc1cf0_0(env: &mut Env, this_: u32) -> () {
    let mut i: u32 = 0;
    let ptr: u32 = env.alloc(4);
    let mut pElem: u32 = 0;
    let mut pCtrl: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 16, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 12, __t2);
    __pc = 1;
    }
    3 => {
    let __t4 = i;
    i = ((__t4) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 12) as u32)) { 11 } else { 2 };
    }
    5 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(pElem + 0, __t3);
    __pc = 3;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = if ((({ let __v = env.fix::<i32>((((pCtrl + 4) as u32) as u32)) - 1; env.set_fix::<i32>((((pCtrl + 4) as u32) as u32), __v); __v }) as i32) == (0 as i32)) { 6 } else { 5 };
    }
    8 => {
    __pc = if (pCtrl != PTR_NULL) { 7 } else { 3 };
    }
    9 => {
    pCtrl = env.fix::<u32>(pElem + 0);
    __pc = 8;
    }
    10 => {
    pElem = (env.fix::<u32>(this_ + 4) + ((i as u32) * 4));
    __pc = 9;
    }
    11 => {
    g00cc1cf0_m_FNV_TCtrlPtr_2(env, ptr, (PTR_NULL as u32));
    __pc = 10;
    }
    12 => {
    i = (0 as u32);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00cc1cf0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00cc1cf0_vdisp_3(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
