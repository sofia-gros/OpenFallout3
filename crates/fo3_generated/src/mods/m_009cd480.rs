pub fn g009cd480_m_ForwardToTarget_0(env: &mut Env, this_: u32, a: f32, b: f32, c: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g009cd480_vdisp_1(env, env.fix::<u32>(this_ + 12), a, b, c);
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g009cd480_vdisp_1(env: &mut Env, obj: u32, a0: f32, a1: f32, a2: i32) -> i32 {
    let __v = env.fix::<u32>(obj);

    0
}
