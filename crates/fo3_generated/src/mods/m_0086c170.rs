pub fn g0086c170_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<f32>(40);
    env.set_g::<f32>(39, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.g::<f32>(39) as f64) > (env.g::<f32>(40) as f64)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = (env.x87_mul(env.x87_add((1.0f32 as f64), (env.g::<f32>(41) as f64)), (env.g::<f32>(39) as f64)) as f32);
    env.set_g::<f32>(39, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.g::<f32>(40);
    env.set_g::<f32>(39, __t3);
    __pc = 0;
    }
    5 => {
    __pc = if ((env.g::<f32>(39) as f64) < (env.g::<f32>(40) as f64)) { 4 } else { 0 };
    }
    6 => {
    let __t4 = (env.x87_mul(env.x87_sub((1.0f32 as f64), (env.g::<f32>(41) as f64)), (env.g::<f32>(39) as f64)) as f32);
    env.set_g::<f32>(39, __t4);
    __pc = 5;
    }
    7 => {
    __pc = if ((env.g::<f32>(39) as f64) > (env.g::<f32>(40) as f64)) { 6 } else { 0 };
    }
    8 => {
    __pc = if ((env.g::<f32>(39) as f64) < (env.g::<f32>(40) as f64)) { 3 } else { 7 };
    }
    _ => { break; }
    }
    }
}
