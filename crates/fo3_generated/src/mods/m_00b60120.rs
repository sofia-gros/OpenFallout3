pub fn g00b60120_fn_0(env: &mut Env, a: f32, b: f32, c: f32, d: f32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_sub((d as f64), (c as f64)) as f32);
    env.set_g::<f32>(3, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = c;
    env.set_g::<f32>(2, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_sub((b as f64), (a as f64)) as f32);
    env.set_g::<f32>(1, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = a;
    env.set_g::<f32>(0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
