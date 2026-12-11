pub fn g0072f920_m_FUN_0072f920_0(env: &mut Env, this_: u32, actor: u32, target: u32) -> i32 {
    let mut result: i32 = 0;
    let mut __pc: u32 = 7;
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
    let __t1 = g0072f920_vdisp_1(env, actor, env.fix::<u32>(this_ + 64), target);
    result = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<u32>(this_ + 64) != PTR_NULL) && g0072f920_vdisp_2(env, env.fix::<u32>(this_ + 64))) && (!((((((env.fix::<u32>(env.fix::<u32>(this_ + 64) + 8) as u32) >> ((11) as u32)) as u8) as i32) & (1 as i32)) != 0))) { 2 } else { 1 };
    }
    4 => {
    let __t2 = g0072f920_vdisp_1(env, actor, target, (0 as u32));
    result = __t2;
    __pc = 1;
    }
    5 => {
    __pc = if ((target != PTR_NULL) && g0072f920_vdisp_2(env, target)) { 4 } else { 1 };
    }
    6 => {
    __pc = if (g0072f920_vdisp_3(env, actor) && (!(target != PTR_NULL))) { 3 } else { 5 };
    }
    7 => {
    result = 50;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0072f920_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}

pub fn g0072f920_vdisp_2(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}

pub fn g0072f920_vdisp_3(env: &mut Env, obj: u32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
