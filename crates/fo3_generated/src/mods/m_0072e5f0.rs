pub fn g0072e5f0_m_FUN_0072e5f0_0(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 4;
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
    __pc = if g0072e5f0_vdisp_3(env, env.fix::<u32>(this_ + 64), 0) { 1 } else { 2 };
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 64) != PTR_NULL) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g0072e5f0_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0072e5f0_vdisp_2(env: &mut Env, obj: u32, a0: i32, a1: u32, a2: i32, a3: i32, a4: i32, a5: i32, a6: i32, a7: i32, a8: i32, a9: i32, a10: i32, a11: i32, a12: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0072e5f0_vdisp_3(env: &mut Env, obj: u32, a0: i32) -> bool {
    let __v = env.fix::<u32>(obj);

    false
}
