pub fn g00beab90_fn_2(env: &mut Env, mut n: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return n;
    __pc = 0;
    }
    2 => {
    __pc = if (((n != PTR_NULL) && (env.fix::<u32>(n + 40) != PTR_NULL)) && (env.fix::<u32>(env.fix::<u32>(n + 40) + 40) != PTR_NULL)) { 3 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(n + 40);
    n = __t1;
    __pc = 2;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00beab90_m_FUN_00beab90_0(env: &mut Env, this_: u32) -> u32 {
    let mut n: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return env.fix::<u32>(n + 60);
    __pc = 1;
    }
    3 => {
    __pc = if ((n != PTR_NULL) && ((g00beab90_vdisp_1(env, n) as i32) == (905 as i32))) { 2 } else { 1 };
    }
    4 => {
    n = g00beab90_fn_2(env, this_);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00beab90_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
