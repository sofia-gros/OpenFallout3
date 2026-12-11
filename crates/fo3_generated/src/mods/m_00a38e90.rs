pub fn g00a38e90_m_FUN_00a38e90_0(env: &mut Env, this_: u32, m_fStartTime: f32, m_fMaximumDistance: f32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (p != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    p = env.fix::<u32>((this_ as u32) + 52);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00a38e90_vdisp_1(env: &mut Env, obj: u32, a0: f32, a1: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
