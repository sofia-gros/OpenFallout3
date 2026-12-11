pub fn g00afbc20_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((((((env.g::<f32>(27) as f64) / (env.g::<f64>(28) as f64)) as f64) * (env.g::<f64>(29) as f64)) as f64) * (env.fix::<i32>(p + 228) as f64)) as f32);
    env.set_g::<f32>(30, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<i8>(env.gptr(26) + 8) != 0) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
