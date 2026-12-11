pub fn g00a568d0_m_add3clobberW_1(env: &mut Env, this_: u32, a: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(a + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(this_ + 4) as f64), (env.fix::<f32>(a + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>((this_ + 0)) as f64), (env.fix::<f32>(a + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00a568d0_m_FUN_00a568d0_0(env: &mut Env, this_: u32, a: u32, b: u32) -> () {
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
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00a568d0_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
