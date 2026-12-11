pub fn g009eceb0_m_Set_1(env: &mut Env, this_: u32, o: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(o + 12);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(o + 8);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(o + 4);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(o + 0);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g009eceb0_m_FUN_009eceb0_0(env: &mut Env, this_: u32, p: u32, f: f32) -> u32 {
    let mut pw: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = f;
    env.set_fix::<f32>(pw, __t1);
    __pc = 1;
    }
    3 => {
    pw = ((this_ + 0) + 12);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
