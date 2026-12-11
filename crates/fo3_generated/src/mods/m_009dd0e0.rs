pub fn g009dd0e0_m_DecRef_1(env: &mut Env, this_: u32) -> () {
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
    env.set_fix::<i16>(this_ + 6, ((env.fix::<i16>(this_ + 6)) - 1));
    __pc = if ((env.fix::<i16>(this_ + 4) != 0) && ((((env.fix::<i16>(this_ + 6)) - 1) as i32) == (0 as i32))) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g009dd0e0_m_IncRef_3(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i16>(this_ + 6);
    env.set_fix::<i16>(this_ + 6, ((__t1) + 1));
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<i16>(this_ + 4) != 0) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g009dd0e0_m_FUN_009dd0e0_0(env: &mut Env, this_: u32, p: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = p;
    env.set_fix::<u32>(this_ + 172, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 172) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (p != PTR_NULL) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
}

pub fn g009dd0e0_vdisp_2(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
