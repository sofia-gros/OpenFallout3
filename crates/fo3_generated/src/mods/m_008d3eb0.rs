pub fn g008d3eb0_m_FUN_008d3eb0_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut scale: f64 = 0.0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((scale as f64) * (env.fix::<f32>(this_ + 104) as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<f32>(this_ + 100) as f64) * (scale as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<f32>(this_ + 96) as f64) * (scale as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t3);
    __pc = 2;
    }
    4 => {
    scale = 6.999040126800537f64;
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
