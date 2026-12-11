pub fn g006bb6b0_m_FUN_006bb6b0_0(env: &mut Env, this_: u32, out: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<f32>(p + 56) as f64) * (6.999040126800537f64 as f64)) as f32);
    env.set_fix::<f32>(out + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<f32>(p + 52) as f64) * (6.999040126800537f64 as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<f32>(p + 48) as f64) * (6.999040126800537f64 as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t3);
    __pc = 2;
    }
    4 => {
    p = env.fix::<u32>(this_ + 8);
    __pc = 3;
    }
    5 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) { 4 } else { 0 };
    }
    _ => { break; }
    }
    }
}
