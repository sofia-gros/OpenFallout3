pub fn g00432b40_m_FUN_00432b40_0(env: &mut Env, this_: u32, output: u32, scale: f32) -> u32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return output;
    __pc = 0;
    }
    2 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(this_ + 8) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>(output + 8, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (env.x87_mul((env.fix::<f32>(this_ + 4) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>(output + 4, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (env.x87_mul((env.fix::<f32>(this_ + 0) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>(output + 0, __t3);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
