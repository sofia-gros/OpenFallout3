pub fn g00798960_m_FUN_00798960_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 136, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 136) != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 136) != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 132, __t2);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if (env.fix::<u32>(this_ + 132) != PTR_NULL) { 7 } else { 6 };
    }
    9 => {
    __pc = 8;
    }
    10 => {
    __pc = if (env.fix::<u32>(this_ + 132) != PTR_NULL) { 9 } else { 6 };
    }
    _ => { break; }
    }
    }
}

pub fn g00798960_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00798960_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
