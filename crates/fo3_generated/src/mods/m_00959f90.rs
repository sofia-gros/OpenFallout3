pub fn g00959f90_m_removeReference_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = this_;
    if __t1 != PTR_NULL {
    g00959f90_vdisp_2(env, __t1);
    }
    let _ = ();
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<i16>(this_ + 6) as i32) == (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = env.fix::<i16>(this_ + 6);
    env.set_fix::<i16>(this_ + 6, ((__t2) - 1));
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<u16>(this_ + 4) as i32) != (0 as i32)) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g00959f90_m_FUN_00959f90_0(env: &mut Env, this_: u32, index: u32, replacement: u32) -> () {
    let mut old: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = replacement;
    env.set_fix::<u32>(((this_ + 224) + ((index as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (old != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    old = env.fix::<u32>((this_ + 224) + ((index as u32) * 4));
    __pc = 3;
    }
    5 => {
    let __t2 = env.fix::<i16>(replacement + 6);
    env.set_fix::<i16>(replacement + 6, ((__t2) + 1));
    __pc = 4;
    }
    6 => {
    __pc = if ((replacement != PTR_NULL) && ((env.fix::<u16>(replacement + 4) as i32) != (0 as i32))) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
}

pub fn g00959f90_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
