pub fn g00afb5f0_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_g::<f32>(25, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_div((1.0f32 as f64), (env.g::<f32>(23) as f64)) as f32);
    env.set_g::<f32>(24, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
