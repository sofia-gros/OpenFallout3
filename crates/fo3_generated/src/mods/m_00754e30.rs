pub fn g00754e30_m_FUN_00754e30_0(env: &mut Env, this_: u32, actor: u32, alternate: bool) -> u32 {
    let mut location: u32 = 0;
    let mut result: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = result;
    env.set_fix::<u32>(this_ + 68, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = result;
    env.set_fix::<u32>(this_ + 72, __t2);
    __pc = 1;
    }
    4 => {
    __pc = if (!alternate) { 2 } else { 3 };
    }
    5 => {
    result = g00754e30_vdisp_1(env, this_, actor, location, alternate);
    __pc = 4;
    }
    6 => {
    return (0 as u32);
    __pc = 5;
    }
    7 => {
    __pc = if (!(location != PTR_NULL)) { 6 } else { 5 };
    }
    8 => {
    location = g00754e30_vdisp_2(env, this_);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00754e30_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32, a2: bool) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}

pub fn g00754e30_vdisp_2(env: &mut Env, obj: u32) -> u32 {
    let __v = env.fix::<u32>(obj);

    PTR_NULL
}
