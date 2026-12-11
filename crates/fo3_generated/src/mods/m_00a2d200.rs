pub fn g00a2d200_fn_0(env: &mut Env, t: f32, a: u32, b: u32, apResult: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(a + 4);
    env.set_fix::<f32>(apResult, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(b + 4);
    env.set_fix::<f32>(apResult, __t2);
    __pc = 0;
    }
    3 => {
    __pc = if ((t as f64) < (1.0f32 as f64)) { 1 } else { 2 };
    }
    _ => { break; }
    }
    }
}
