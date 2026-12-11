pub fn g00e53200_m_FUN_00e53200_0(env: &mut Env, this_: u32, f: f32) -> u32 {
    let mut __pc: u32 = 5;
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
    let __t1 = (env.x87_mul((env.fix::<f32>(this_ + 12) as f64), (f as f64)) as f32);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (f as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (f as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (f as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
