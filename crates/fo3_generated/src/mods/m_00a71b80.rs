pub fn g00a71b80_m_Init_0(env: &mut Env, this_: u32, a1: f32, a2: f32, a3: f32, a4: f32, a5: f32, a6: f32, flag: u8) -> u32 {
    let mut p: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return p;
    __pc = 0;
    }
    2 => {
    let __t1 = a6;
    env.set_fix::<f32>(p + 20, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = a5;
    env.set_fix::<f32>(p + 16, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = a4;
    env.set_fix::<f32>(p + 12, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = a3;
    env.set_fix::<f32>(p + 8, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = a2;
    env.set_fix::<f32>(p + 4, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = flag;
    env.set_fix::<u8>(p + 24, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = a1;
    env.set_fix::<f32>(p + 0, __t7);
    __pc = 7;
    }
    9 => {
    p = this_;
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
