pub fn g00e62af0_fn_1(env: &mut Env) -> f32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 1.0f32;
    __pc = 0;
    }
    2 => {
    let __t1 = ((((env.g::<i32>(99) as i32) * (3 as i32)) as i32) << ((((env.g::<i32>(100) as i32) & (31 as i32))) as u32));
    env.set_g::<i32>(99, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00e62af0_fn_0(env: &mut Env, out: u32, a: f32, b: f32) -> () {
    let mut r: f32 = 0.0;
    let mut v: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<f32>(out + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_fix::<f32>(out + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = v;
    env.set_fix::<f32>(out + 0, __t3);
    __pc = 2;
    }
    4 => {
    v = (env.x87_mul(env.x87_sub((b as f64), (a as f64)), env.x87_add((r as f64), (a as f64))) as f32);
    __pc = 3;
    }
    5 => {
    r = g00e62af0_fn_1(env);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
