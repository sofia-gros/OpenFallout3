pub fn g00569d10_m_FUN_00569d10_0(env: &mut Env, this_: u32, index: i32, out1: u32, out2: u32) -> () {
    let mut entry: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<f32>((entry + 16) + 8) as f64) * (6.9990401268005371f64 as f64)) as f32);
    env.set_fix::<f32>(out2 + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<f32>((entry + 16) + 4) as f64) * (6.9990401268005371f64 as f64)) as f32);
    env.set_fix::<f32>(out2 + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<f32>((entry + 16) + 0) as f64) * (6.9990401268005371f64 as f64)) as f32);
    env.set_fix::<f32>(out2 + 0, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (((env.fix::<f32>((entry + 0) + 8) as f64) * (6.9990401268005371f64 as f64)) as f32);
    env.set_fix::<f32>(out1 + 8, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (((env.fix::<f32>((entry + 0) + 4) as f64) * (6.9990401268005371f64 as f64)) as f32);
    env.set_fix::<f32>(out1 + 4, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (((env.fix::<f32>((entry + 0) + 0) as f64) * (6.9990401268005371f64 as f64)) as f32);
    env.set_fix::<f32>(out1 + 0, __t6);
    __pc = 5;
    }
    7 => {
    entry = (env.fix::<u32>(this_ + 16) + ((index as u32) * 64));
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
