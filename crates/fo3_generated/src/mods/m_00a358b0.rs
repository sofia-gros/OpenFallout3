pub fn g00a358b0_m_FUN_00a358b0_0(env: &mut Env, this_: u32, afStartTime: f32, afEndTime: f32) -> () {
    let mut us: u16 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((us as u16) < (env.fix::<u16>(this_ + 56) as u16)) { 3 } else { 0 };
    }
    2 => {
    us = ((us) + 1);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if ((us as u16) < (env.fix::<u16>(this_ + 56) as u16)) { 3 } else { 0 };
    }
    5 => {
    us = (0 as u16);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00a358b0_vdisp_1(env: &mut Env, obj: u32, a0: f32, a1: f32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
