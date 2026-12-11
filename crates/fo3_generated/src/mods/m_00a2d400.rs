pub fn g00a2d400_m_FUN_00a2d400_0(env: &mut Env, this_: u32, in_: u32) -> () {
    let mut scale: f32 = 0.0;
    let out: u32 = env.alloc(40);
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(env.fix::<u32>(this_ + 32) + 4);
    env.set_fix::<f32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<f32>((in_ + 16) + 12);
    env.set_fix::<f32>((out + 16) + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = ((-(env.fix::<f32>((in_ + 16) + 8) as f64)) as f32);
    env.set_fix::<f32>((out + 16) + 8, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = ((-(env.fix::<f32>((in_ + 16) + 4) as f64)) as f32);
    env.set_fix::<f32>((out + 16) + 4, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = ((-(env.fix::<f32>((in_ + 16) + 0) as f64)) as f32);
    env.set_fix::<f32>((out + 16) + 0, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = (env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 16) + 12) as f64), (scale as f64)), (env.fix::<f32>((in_ + 0) + 12) as f64)) as f32);
    env.set_fix::<f32>((out + 0) + 12, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = (env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 16) + 8) as f64), (scale as f64)), (env.fix::<f32>((in_ + 0) + 8) as f64)) as f32);
    env.set_fix::<f32>((out + 0) + 8, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = (env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 16) + 4) as f64), (scale as f64)), (env.fix::<f32>((in_ + 0) + 4) as f64)) as f32);
    env.set_fix::<f32>((out + 0) + 4, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = (env.x87_add(env.x87_mul((env.fix::<f32>((this_ + 16) + 0) as f64), (scale as f64)), (env.fix::<f32>((in_ + 0) + 0) as f64)) as f32);
    env.set_fix::<f32>((out + 0) + 0, __t9);
    __pc = 9;
    }
    11 => {
    let __t10 = env.fix::<i32>(in_ + 32);
    env.set_fix::<i32>(out + 36, __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = env.fix::<i32>(in_ + 36);
    env.set_fix::<i32>(out + 32, __t11);
    __pc = 11;
    }
    13 => {
    __pc = 12;
    }
    14 => {
    scale = env.fix::<f32>((in_ + 16) + 12);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}

pub fn g00a2d400_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
