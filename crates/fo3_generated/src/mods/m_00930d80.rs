pub fn g00930d80_fn_0(env: &mut Env, scale: f32, dst: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>((dst + 96) + 60) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((dst + 96) + 60, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.fix::<f32>((dst + 96) + 56) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((dst + 96) + 56, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_mul((env.fix::<f32>((dst + 96) + 52) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((dst + 96) + 52, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>((dst + 96) + 48) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((dst + 96) + 48, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_mul((env.fix::<f32>((dst + 32) + 60) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((dst + 32) + 60, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.x87_mul((env.fix::<f32>((dst + 32) + 56) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((dst + 32) + 56, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (env.x87_mul((env.fix::<f32>((dst + 32) + 52) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((dst + 32) + 52, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (env.x87_mul((env.fix::<f32>((dst + 32) + 48) as f64), (scale as f64)) as f32);
    env.set_fix::<f32>((dst + 32) + 48, __t8);
    __pc = 7;
    }
    9 => {
    __pc = if ((dst != PTR_NULL) && ((scale as f64) != (1.0f32 as f64))) { 8 } else { 0 };
    }
    _ => { break; }
    }
    }
}
