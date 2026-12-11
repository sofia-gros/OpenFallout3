pub fn g00ce8180_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.g::<f32>(4) as f64) * (env.g::<f64>(5) as f64)) as f32);
    env.set_g::<f32>(6, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
