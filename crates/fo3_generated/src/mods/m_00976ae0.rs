pub fn g00976ae0_m_FUN_00976ae0_0(env: &mut Env, this_: u32, source: u32) -> () {
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>((source + 16) + ((15 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((15 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>((source + 16) + ((14 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((14 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>((source + 16) + ((13 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((13 as u32) * 4)), __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>((source + 16) + ((12 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((12 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<f32>((source + 16) + ((11 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((11 as u32) * 4)), __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<f32>((source + 16) + ((10 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((10 as u32) * 4)), __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<f32>((source + 16) + ((9 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((9 as u32) * 4)), __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<f32>((source + 16) + ((8 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((8 as u32) * 4)), __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = env.fix::<f32>((source + 16) + ((7 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((7 as u32) * 4)), __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = env.fix::<f32>((source + 16) + ((6 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((6 as u32) * 4)), __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = env.fix::<f32>((source + 16) + ((5 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((5 as u32) * 4)), __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = env.fix::<f32>((source + 16) + ((4 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((4 as u32) * 4)), __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = env.fix::<f32>((source + 16) + ((3 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((3 as u32) * 4)), __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = env.fix::<f32>((source + 16) + ((2 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((2 as u32) * 4)), __t14);
    __pc = 13;
    }
    15 => {
    let __t15 = env.fix::<f32>((source + 16) + ((1 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((1 as u32) * 4)), __t15);
    __pc = 14;
    }
    16 => {
    let __t16 = env.fix::<f32>((source + 16) + ((0 as u32) * 4));
    env.set_fix::<f32>(((this_ + 16) + ((0 as u32) * 4)), __t16);
    __pc = 15;
    }
    17 => {
    let __t17 = env.fix::<f32>(source + 4);
    env.set_fix::<f32>(this_ + 4, __t17);
    __pc = 16;
    }
    18 => {
    let __t18 = env.fix::<f32>(source + 0);
    env.set_fix::<f32>(this_ + 0, __t18);
    __pc = 17;
    }
    _ => { break; }
    }
    }
}
