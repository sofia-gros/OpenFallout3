pub fn g00a50a80_fn_0(env: &mut Env, v: u32, s: u32, dest: u32, cursor: u32) -> () {
    let mut r: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(v + 20);
    env.set_fix::<f32>(env.ptr_add(r, (-((((1 as i64)) * 80)))) + 64, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(v + 16);
    env.set_fix::<f32>(env.ptr_add(r, (-((((1 as i64)) * 80)))) + 60, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(v + 4);
    env.set_fix::<f32>(env.ptr_add(r, (-((((1 as i64)) * 80)))) + 56, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.x87_mul((env.fix::<f32>(v + 12) as f64), (env.fix::<f32>(s + 4) as f64)) as f32);
    env.set_fix::<f32>(env.ptr_add(r, (-((((1 as i64)) * 80)))) + 52, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.x87_mul((env.fix::<f32>(v + 8) as f64), (env.fix::<f32>(s + 4) as f64)) as f32);
    env.set_fix::<f32>(env.ptr_add(r, (-((((1 as i64)) * 80)))) + 48, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = r;
    env.set_fix::<u32>(cursor + 0, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.ptr_add(r, (((1 as i64)) * 80));
    r = __t7;
    __pc = 6;
    }
    8 => {
    let __t8 = (9 as u8);
    env.set_fix::<u8>(((r + 0) as u32), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = ((((env.fix::<f32>(r + 0) as f64) as f64) + (env.g::<f64>(17) as f64)) as f32);
    env.set_fix::<f32>(r + 0, __t9);
    __pc = 8;
    }
    10 => {
    r = env.fix::<u32>(cursor + 0);
    __pc = 9;
    }
    11 => {
    let __t10 = (env.x87_mul((env.fix::<f32>(s + 8) as f64), (env.fix::<f32>(v + 0) as f64)) as f32);
    env.set_fix::<f32>(dest + 12, __t10);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
