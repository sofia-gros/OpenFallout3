pub fn g00a56a00_m_FUN_00a56a00_0(env: &mut Env, this_: u32, v: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(v + 12) as f64), (env.fix::<f32>(this_ + 44) as f64)) as f32);
    env.set_fix::<f32>(v + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(v + 8) as f64), (env.fix::<f32>(this_ + 40) as f64)) as f32);
    env.set_fix::<f32>(v + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(v + 4) as f64), (env.fix::<f32>(this_ + 36) as f64)) as f32);
    env.set_fix::<f32>(v + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_add((env.fix::<f32>(v + 0) as f64), (env.fix::<f32>(this_ + 32) as f64)) as f32);
    env.set_fix::<f32>(v + 0, __t4);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}

pub fn g00a56a00_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
