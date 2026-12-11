pub fn g00c9ebe0_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_div((1.0f32 as f64), (env.g::<f32>(2) as f64)) as f32);
    env.set_g::<f32>(3, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
