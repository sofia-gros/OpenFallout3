pub fn g00cfd800_fn_0(env: &mut Env) -> () {
    let mut s: f32 = 0.0;
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.g::<f64>(0) as f64) * (((env.g::<f64>(2) as f64) / (((s as f64) * (env.g::<f64>(1) as f64)) as f64)) as f64)) as f32);
    env.set_g::<f32>(487, __t1);
    __pc = 0;
    }
    2 => {
    s = ((env.g::<f64>(1)).sqrt() as f32);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
