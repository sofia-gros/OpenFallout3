pub fn g00c91080_m_FUN_00c91080_0(env: &mut Env, this_: u32, a: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g00c91080_vdisp_1(env, env.fix::<u32>(this_ + 8), a);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g00c91080_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
