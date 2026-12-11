pub fn g009ecee0_m_FUN_009ecee0_0(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g009ecee0_vdisp_1(env, env.fix::<u32>(this_ + 24));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g009ecee0_vdisp_1(env: &mut Env, obj: u32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
