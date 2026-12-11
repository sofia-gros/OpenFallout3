pub fn g009e2ec0_m_FUN_009e2ec0_0(env: &mut Env, this_: u32, a: u32, b: u32, c: u32) -> () {
    let mut d: f32 = 0.0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(c + ((3 as u32) * 4));
    env.set_fix::<f32>(((this_ + 48) + ((3 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(c + ((2 as u32) * 4));
    env.set_fix::<f32>(((this_ + 48) + ((2 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(c + ((1 as u32) * 4));
    env.set_fix::<f32>(((this_ + 48) + ((1 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(c + ((0 as u32) * 4));
    env.set_fix::<f32>(((this_ + 48) + ((0 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(b + ((3 as u32) * 4));
    env.set_fix::<f32>(((this_ + 32) + ((3 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(b + ((2 as u32) * 4));
    env.set_fix::<f32>(((this_ + 32) + ((2 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(b + ((1 as u32) * 4));
    env.set_fix::<f32>(((this_ + 32) + ((1 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(b + ((0 as u32) * 4));
    env.set_fix::<f32>(((this_ + 32) + ((0 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = ((-(d as f64)) as f32);
    env.set_fix::<f32>(((this_ + 16) + ((3 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    d = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(a + ((0 as u32) * 4)) as f64), (env.fix::<f32>(b + ((0 as u32) * 4)) as f64)), env.x87_mul((env.fix::<f32>(a + ((1 as u32) * 4)) as f64), (env.fix::<f32>(b + ((1 as u32) * 4)) as f64))), env.x87_mul((env.fix::<f32>(a + ((2 as u32) * 4)) as f64), (env.fix::<f32>(b + ((2 as u32) * 4)) as f64))) as f32);
    __pc = 9;
    }
    11 => {
    let __t10 = env.fix::<f32>(a + ((3 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((3 as u32) * 4)), __t10);
    __pc = 10;
    }
    12 => {
    let __t11 = env.fix::<f32>(a + ((2 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((2 as u32) * 4)), __t11);
    __pc = 11;
    }
    13 => {
    let __t12 = env.fix::<f32>(a + ((1 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((1 as u32) * 4)), __t12);
    __pc = 12;
    }
    14 => {
    let __t13 = env.fix::<f32>(a + ((0 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((0 as u32) * 4)), __t13);
    __pc = 13;
    }
    15 => {
    let __t14 = (env.obj_base(59, 4) as i32);
    env.set_fix::<i32>(this_ + 0, __t14);
    __pc = 14;
    }
    16 => {
    let __t15 = 27;
    env.set_fix::<i32>(this_ + 12, __t15);
    __pc = 15;
    }
    17 => {
    let __t16 = 0;
    env.set_fix::<i32>(this_ + 8, __t16);
    __pc = 16;
    }
    18 => {
    let __t17 = (1 as i16);
    env.set_fix::<i16>(this_ + 6, __t17);
    __pc = 17;
    }
    _ => { break; }
    }
    }
}
