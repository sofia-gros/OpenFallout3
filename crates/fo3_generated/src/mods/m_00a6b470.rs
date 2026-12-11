pub fn g00a6b470_m_FUN_00a6b470_0(env: &mut Env, this_: u32, a: u32, b: u32, c: u32, d: u32) -> () {
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(d + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 156, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(d + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 152, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(d + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 148, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(d + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 144, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>(b + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 140, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>(b + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 136, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>(b + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 132, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>(b + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 128, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>(c + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 124, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>(c + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 120, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<f32>(c + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 116, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<f32>(c + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 112, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = env.fix::<f32>(a + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 108, __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = env.fix::<f32>(a + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 104, __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = env.fix::<f32>(a + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 100, __t15);
    __pc = 14;
    }
    16 => {
    let __t16 = env.fix::<f32>(a + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 96, __t16);
    __pc = 15;
    }
    _ => { break; }
    }
    }
}
