pub fn g00a4e360_fn_0(env: &mut Env, param_1: u32, param_2: u32, param_3: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.ptr_add(p, (((8 as i64)) * 4)) as u32);
    env.set_fix::<u32>(param_3, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (23 as i8);
    env.set_fix::<i8>((((p + ((0 as u32) * 4)) as u32) + ((0 as u32) * 1)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((((env.fix::<f32>(p + ((0 as u32) * 4)) as f64) as f64) + (env.g::<f64>(17) as f64)) as f32);
    env.set_fix::<f32>((p + ((0 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(param_2 + ((3 as u32) * 4));
    env.set_fix::<f32>((p + ((7 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(param_2 + ((2 as u32) * 4));
    env.set_fix::<f32>((p + ((6 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(param_2 + ((1 as u32) * 4));
    env.set_fix::<f32>((p + ((5 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(param_2 + ((0 as u32) * 4));
    env.set_fix::<f32>((p + ((4 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(param_1 + ((3 as u32) * 4));
    env.set_fix::<f32>((p + ((3 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>(param_1 + ((2 as u32) * 4));
    env.set_fix::<f32>((p + ((2 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>(param_1 + ((1 as u32) * 4));
    env.set_fix::<f32>((p + ((1 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<f32>(param_1 + ((0 as u32) * 4));
    env.set_fix::<f32>((p + ((0 as u32) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    p = env.fix::<u32>((param_3 as u32));
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
