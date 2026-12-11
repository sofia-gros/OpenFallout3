pub fn g00978440_m_FUN_00978440_0(env: &mut Env, this_: u32, position: u32, rotation: u32) -> () {
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>((this_ + 64) + 12, __t1);
    let __t2 = __t1;
    env.set_fix::<f32>((this_ + 64) + 8, __t2);
    let __t3 = __t2;
    env.set_fix::<f32>((this_ + 64) + 4, __t3);
    let __t4 = __t3;
    env.set_fix::<f32>((this_ + 64) + 0, __t4);
    __pc = 0;
    }
    2 => {
    let __t5 = env.fix::<f32>(rotation + 12);
    env.set_fix::<f32>((this_ + 48) + 12, __t5);
    __pc = 1;
    }
    3 => {
    let __t6 = env.fix::<f32>(rotation + 8);
    env.set_fix::<f32>((this_ + 48) + 8, __t6);
    __pc = 2;
    }
    4 => {
    let __t7 = env.fix::<f32>(rotation + 4);
    env.set_fix::<f32>((this_ + 48) + 4, __t7);
    __pc = 3;
    }
    5 => {
    let __t8 = env.fix::<f32>(rotation + 0);
    env.set_fix::<f32>((this_ + 48) + 0, __t8);
    __pc = 4;
    }
    6 => {
    let __t9 = env.fix::<f32>(rotation + 12);
    env.set_fix::<f32>((this_ + 32) + 12, __t9);
    __pc = 5;
    }
    7 => {
    let __t10 = env.fix::<f32>(rotation + 8);
    env.set_fix::<f32>((this_ + 32) + 8, __t10);
    __pc = 6;
    }
    8 => {
    let __t11 = env.fix::<f32>(rotation + 4);
    env.set_fix::<f32>((this_ + 32) + 4, __t11);
    __pc = 7;
    }
    9 => {
    let __t12 = env.fix::<f32>(rotation + 0);
    env.set_fix::<f32>((this_ + 32) + 0, __t12);
    __pc = 8;
    }
    10 => {
    let __t13 = 0.0f32;
    env.set_fix::<f32>((this_ + 16) + 12, __t13);
    __pc = 9;
    }
    11 => {
    let __t14 = env.fix::<f32>(position + 8);
    env.set_fix::<f32>((this_ + 16) + 8, __t14);
    __pc = 10;
    }
    12 => {
    let __t15 = env.fix::<f32>(position + 4);
    env.set_fix::<f32>((this_ + 16) + 4, __t15);
    __pc = 11;
    }
    13 => {
    let __t16 = env.fix::<f32>(position + 0);
    env.set_fix::<f32>((this_ + 16) + 0, __t16);
    __pc = 12;
    }
    14 => {
    let __t17 = 0.0f32;
    env.set_fix::<f32>((this_ + 0) + 12, __t17);
    __pc = 13;
    }
    15 => {
    let __t18 = env.fix::<f32>(position + 8);
    env.set_fix::<f32>((this_ + 0) + 8, __t18);
    __pc = 14;
    }
    16 => {
    let __t19 = env.fix::<f32>(position + 4);
    env.set_fix::<f32>((this_ + 0) + 4, __t19);
    __pc = 15;
    }
    17 => {
    let __t20 = env.fix::<f32>(position + 0);
    env.set_fix::<f32>((this_ + 0) + 0, __t20);
    __pc = 16;
    }
    _ => { break; }
    }
    }
}
