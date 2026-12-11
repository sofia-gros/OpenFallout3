pub fn g004e8710_m_FUN_004e8710_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = value;
    env.set_fix::<f32>(this_ + 32, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g004e8710_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
