pub fn g00df9b20_fn_1(env: &mut Env) -> f32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(360);
    __pc = 0;
    }
    2 => {
    let __t1 = ((((env.g::<i32>(358) as i32) * (3 as i32)) as i32) << ((((env.g::<i32>(359) as i32) & (31 as i32))) as u32));
    env.set_g::<i32>(358, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g00df9b20_fn_0(env: &mut Env, mut a: f32, b: f32, out: u32) -> () {
    let mut t: f32 = 0.0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = a;
    env.set_fix::<f32>((out + ((2 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<f32>((out + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = a;
    env.set_fix::<f32>((out + ((0 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul(env.x87_add((t as f64), (a as f64)), env.x87_sub((b as f64), (a as f64))) as f32);
    a = __t4;
    __pc = 3;
    }
    5 => {
    t = g00df9b20_fn_1(env);
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
