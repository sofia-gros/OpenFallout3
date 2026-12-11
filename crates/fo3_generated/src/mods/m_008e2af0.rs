pub fn g008e2af0_m_SetHidden_4(env: &mut Env, this_: u32, show: bool) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(this_ + 48) as u32) | (1 as u32));
    env.set_fix::<u32>(this_ + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u32>(this_ + 48) as u32) & ((!1) as u32));
    env.set_fix::<u32>(this_ + 48, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if (!show) { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g008e2af0_m_FUN_008e2af0_0(env: &mut Env, this_: u32, a: bool, b: bool, c: bool) -> () {
    let mut target: u32 = 0;
    let mut group: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 0;
    }
    3 => {
    __pc = if ((env.fix::<i32>(group + 24) as i32) == (0 as i32)) { 2 } else { 0 };
    }
    4 => {
    group = env.fix::<u32>(this_ + 132);
    __pc = 3;
    }
    5 => {
    __pc = if (((!a) && (!b)) && (!c)) { 1 } else { 4 };
    }
    6 => {
    __pc = if (target != PTR_NULL) { 5 } else { 0 };
    }
    7 => {
    target = g008e2af0_vdisp_3(env, env.fix::<u32>(this_ + 88));
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    _ => { break; }
    }
    }
}

pub fn g008e2af0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g008e2af0_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g008e2af0_vdisp_3(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
