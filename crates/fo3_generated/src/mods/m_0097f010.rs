pub fn g0097f010_fn_2(env: &mut Env, s: u32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.ptr_add((s as u32), (env.fix::<i8>(s + 5) as i64));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0097f010_fn_3(env: &mut Env, s: u32) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.ptr_add(p, (env.fix::<i8>(p + ((16 as u32) * 1)) as i64)) as u32);
    __pc = 0;
    }
    2 => {
    p = g0097f010_fn_2(env, s);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0097f010_fn_0(env: &mut Env, p: u32) -> () {
    let mut ob: u32 = 0;
    let mut d: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    d = g0097f010_fn_3(env, env.fix::<u32>(p + 4));
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i8>(env.fix::<u32>(p + 4) + 4) as i32) == (3 as i32)) { 2 } else { 0 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    ob = g0097f010_fn_2(env, env.fix::<u32>(p + 4));
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<i8>(env.fix::<u32>(p + 0) + 4) as i32) == (3 as i32)) { 5 } else { 3 };
    }
    7 => {
    return;
    __pc = 6;
    }
    8 => {
    __pc = if (((env.fix::<i8>(env.fix::<u32>(p + 0) + 4) as i32) == (3 as i32)) && ((env.fix::<i8>(env.fix::<u32>(p + 4) + 4) as i32) == (3 as i32))) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
}

pub fn g0097f010_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
