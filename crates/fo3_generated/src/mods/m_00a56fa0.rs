pub fn g00a56fa0_fn_0(env: &mut Env, param_1: u32, param_2: i32, param_3: i32, param_4: i32, param_5: u32) -> () {
    let mut base: u32 = 0;
    let mut keep: i32 = 0;
    let mut p3: u32 = 0;
    let mut p2: u32 = 0;
    let mut q2: u32 = 0;
    let mut f2: f32 = 0.0;
    let mut f3: f32 = 0.0;
    let mut p4: u32 = 0;
    let mut dot: f32 = 0.0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<f32>(63);
    env.set_fix::<f32>((param_5 + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((-(f3 as f64)) as f32);
    env.set_fix::<f32>((param_5 + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((-(f2 as f64)) as f32);
    env.set_fix::<f32>((param_5 + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = ((-(env.fix::<f32>(param_5 + ((0 as u32) * 4)) as f64)) as f32);
    env.set_fix::<f32>((param_5 + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    __pc = if ((dot as f64) > (0.0f32 as f64)) { 4 } else { 0 };
    }
    6 => {
    dot = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(p4 + ((1 as u32) * 4)) as f64), (f2 as f64)), env.x87_mul((env.fix::<f32>(p4 + ((0 as u32) * 4)) as f64), (env.fix::<f32>(param_5 + ((0 as u32) * 4)) as f64))), env.x87_mul((env.fix::<f32>(p4 + ((2 as u32) * 4)) as f64), (f3 as f64))) as f32);
    __pc = 5;
    }
    7 => {
    p4 = (env.ptr_add((base as u32), (((param_4 as i32) << ((4) as u32)) as i64)) as u32);
    __pc = 6;
    }
    8 => {
    let __t5 = 0.0f32;
    env.set_fix::<f32>((param_5 + ((3 as u32) * 4)), __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = f3;
    env.set_fix::<f32>((param_5 + ((2 as u32) * 4)), __t6);
    __pc = 8;
    }
    10 => {
    let __t7 = f2;
    env.set_fix::<f32>((param_5 + ((1 as u32) * 4)), __t7);
    __pc = 9;
    }
    11 => {
    let __t8 = (env.x87_sub(env.x87_mul((env.fix::<f32>(p3 + ((2 as u32) * 4)) as f64), (env.fix::<f32>(p2 + ((1 as u32) * 4)) as f64)), env.x87_mul((env.fix::<f32>(p2 + ((2 as u32) * 4)) as f64), (env.fix::<f32>(p3 + ((1 as u32) * 4)) as f64))) as f32);
    env.set_fix::<f32>((param_5 + ((0 as u32) * 4)), __t8);
    __pc = 10;
    }
    12 => {
    f3 = (env.x87_sub(env.x87_mul((env.fix::<f32>(p2 + ((0 as u32) * 4)) as f64), (env.fix::<f32>(p3 + ((1 as u32) * 4)) as f64)), env.x87_mul((env.fix::<f32>(p2 + ((1 as u32) * 4)) as f64), (env.fix::<f32>(p3 + ((0 as u32) * 4)) as f64))) as f32);
    __pc = 11;
    }
    13 => {
    f2 = (env.x87_sub(env.x87_mul((env.fix::<f32>(q2 + ((2 as u32) * 4)) as f64), (env.fix::<f32>(p3 + ((0 as u32) * 4)) as f64)), env.x87_mul((env.fix::<f32>(p3 + ((2 as u32) * 4)) as f64), (env.fix::<f32>(q2 + ((0 as u32) * 4)) as f64))) as f32);
    __pc = 12;
    }
    14 => {
    q2 = (env.ptr_add((base as u32), (((param_2 as i32) << ((4) as u32)) as i64)) as u32);
    __pc = 13;
    }
    15 => {
    p2 = (env.ptr_add((base as u32), (((keep as i32) << ((4) as u32)) as i64)) as u32);
    __pc = 14;
    }
    16 => {
    p3 = (env.ptr_add((base as u32), (((param_3 as i32) << ((4) as u32)) as i64)) as u32);
    __pc = 15;
    }
    17 => {
    keep = param_2;
    __pc = 16;
    }
    18 => {
    base = (env.fix::<i32>(param_1) as u32);
    __pc = 17;
    }
    _ => { break; }
    }
    }
}
