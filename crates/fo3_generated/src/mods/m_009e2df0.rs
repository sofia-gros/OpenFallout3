pub fn g009e2df0_m_Shape_2df0_1(env: &mut Env, this_: u32, t: i32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    env.set_fix::<i16>(this_ + 6, (1 as i16));
    env.set_fix::<i32>(this_ + 8, 0);
    env.set_fix::<i32>(this_ + 12, t);
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g009e2df0_m_FUN_009e2df0_0(env: &mut Env, this_: u32, v: u32, aabb: u32) -> () {
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((((env.fix::<f32>((aabb + 16) + 12) as f64) * (0.5f64 as f64)) as f64) + (((env.fix::<f32>((aabb + 0) + 12) as f64) * (0.5f64 as f64)) as f64)) as f32);
    env.set_fix::<f32>((this_ + 32) + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((((env.fix::<f32>((aabb + 16) + 8) as f64) * (0.5f64 as f64)) as f64) + (((env.fix::<f32>((aabb + 0) + 8) as f64) * (0.5f64 as f64)) as f64)) as f32);
    env.set_fix::<f32>((this_ + 32) + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((((env.fix::<f32>((aabb + 16) + 4) as f64) * (0.5f64 as f64)) as f64) + (((env.fix::<f32>((aabb + 0) + 4) as f64) * (0.5f64 as f64)) as f64)) as f32);
    env.set_fix::<f32>((this_ + 32) + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (((((env.fix::<f32>((aabb + 16) + 0) as f64) * (0.5f64 as f64)) as f64) + (((env.fix::<f32>((aabb + 0) + 0) as f64) * (0.5f64 as f64)) as f64)) as f32);
    env.set_fix::<f32>((this_ + 32) + 0, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (((env.fix::<f32>((this_ + 48) + 12) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>((this_ + 48) + 12, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (((env.fix::<f32>((this_ + 48) + 8) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>((this_ + 48) + 8, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (((env.fix::<f32>((this_ + 48) + 4) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>((this_ + 48) + 4, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (((env.fix::<f32>((this_ + 48) + 0) as f64) * (0.5f64 as f64)) as f32);
    env.set_fix::<f32>((this_ + 48) + 0, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.x87_sub((env.fix::<f32>((aabb + 16) + 12) as f64), (env.fix::<f32>((aabb + 0) + 12) as f64)) as f32);
    env.set_fix::<f32>((this_ + 48) + 12, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = (env.x87_sub((env.fix::<f32>((aabb + 16) + 8) as f64), (env.fix::<f32>((aabb + 0) + 8) as f64)) as f32);
    env.set_fix::<f32>((this_ + 48) + 8, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (env.x87_sub((env.fix::<f32>((aabb + 16) + 4) as f64), (env.fix::<f32>((aabb + 0) + 4) as f64)) as f32);
    env.set_fix::<f32>((this_ + 48) + 4, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = (env.x87_sub((env.fix::<f32>((aabb + 16) + 0) as f64), (env.fix::<f32>((aabb + 0) + 0) as f64)) as f32);
    env.set_fix::<f32>((this_ + 48) + 0, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = env.fix::<f32>(v + 12);
    env.set_fix::<f32>((this_ + 16) + 12, __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = env.fix::<f32>(v + 8);
    env.set_fix::<f32>((this_ + 16) + 8, __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = env.fix::<f32>(v + 4);
    env.set_fix::<f32>((this_ + 16) + 4, __t15);
    __pc = 14;
    }
    16 => {
    let __t16 = env.fix::<f32>(v + 0);
    env.set_fix::<f32>((this_ + 16) + 0, __t16);
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    18 => {
    g009e2df0_m_Shape_2df0_1(env, this_, 27);
    let __t17 = (env.obj_base(61, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t17);
    __pc = 17;
    }
    _ => { break; }
    }
    }
}
