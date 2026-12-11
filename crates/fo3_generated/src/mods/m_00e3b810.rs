pub fn g00e3b810_fn_0(env: &mut Env, src: u32, d: u32, out: u32, s: u32) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_mul((env.fix::<f32>(s + ((2 as u32) * 4)) as f64), (env.fix::<f32>(src + 0) as f64)) as f32);
    env.set_fix::<f32>(d + 28, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(src + 20);
    env.set_fix::<f32>(out + 16, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(src + 16);
    env.set_fix::<f32>(out + 12, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(src + 4);
    env.set_fix::<f32>(out + 8, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_mul((env.fix::<f32>(src + 12) as f64), (env.fix::<f32>(s + ((1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(out + 4, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.x87_mul((env.fix::<f32>(src + 8) as f64), (env.fix::<f32>(s + ((1 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>(out + 0, __t6);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
