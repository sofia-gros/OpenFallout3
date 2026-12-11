pub fn g0056b3d0_m_FUN_0056b3d0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    return g0056b3d0_vdisp_1(env, env.fix::<u32>(this_ + 8));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 8) != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g0056b3d0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
