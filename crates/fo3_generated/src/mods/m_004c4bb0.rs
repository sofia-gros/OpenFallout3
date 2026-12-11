pub fn g004c4bb0_m_FUN_004c4bb0_0(env: &mut Env, this_: u32) -> () {
    let mut value: f32 = 0.0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<f32>(current + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (1 as u8);
    env.set_fix::<u8>(this_ + 24, __t2);
    __pc = 1;
    }
    3 => {
    current = env.fix::<u32>(this_ + 1784);
    __pc = 2;
    }
    4 => {
    value = 0.005f32;
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g004c4bb0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
