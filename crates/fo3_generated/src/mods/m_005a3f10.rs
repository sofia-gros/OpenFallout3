pub fn g005a3f10_m_FUN_005aa030_1(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 28, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>(this_ + 24, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u8);
    env.set_fix::<u8>(this_ + 17, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (0 as u8);
    env.set_fix::<u8>(this_ + 16, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 12, __t5);
    __pc = 5;
    }
    7 => {
    let __t6 = 0;
    env.set_fix::<i32>(this_ + 8, __t6);
    __pc = 6;
    }
    8 => {
    let __t7 = env.obj_base(45, 4);
    env.set_fix::<u32>(this_ + 0, __t7);
    __pc = 7;
    }
    9 => {
    let __t8 = 0.0f32;
    env.set_fix::<f32>(this_ + 20, __t8);
    __pc = 8;
    }
    10 => {
    let __t9 = env.g::<f32>(46);
    env.set_fix::<f32>(this_ + 4, __t9);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g005a3f10_m_FUN_005a3f10_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_to_i64((value as f64)) as i32);
    env.set_fix::<i32>(p + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = p;
    env.set_fix::<u32>(this_ + 40, __t2);
    __pc = 1;
    }
    3 => {
    let __t3: u32 = env.alloc(32);
    g005a3f10_m_FUN_005aa030_1(env, __t3);
    let __t4 = __t3;
    p = __t4;
    __pc = 2;
    }
    4 => {
    __pc = if (!(p != PTR_NULL)) { 3 } else { 1 };
    }
    5 => {
    p = env.fix::<u32>(this_ + 40);
    __pc = 4;
    }
    6 => {
    __pc = if (((env.fix::<u8>(this_ + 32) as i32) == (15 as i32)) || ((env.fix::<u8>(this_ + 32) as i32) == (28 as i32))) { 5 } else { 0 };
    }
    _ => { break; }
    }
    }
}
