pub fn g008f15a0_fn_0(env: &mut Env, x: f32, y: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = y;
    env.set_g::<f32>(2, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_mul((env.g::<f32>(0) as f64), (x as f64)) as f32);
    env.set_g::<f32>(1, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
