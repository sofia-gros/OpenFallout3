pub fn g0079e0a0_m_FUN_0079e0a0_0(env: &mut Env, this_: u32, other: u32) -> () {
    let mut __pc: u32 = 27;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u8>(this_ + 101) as u8) + (env.fix::<u8>(other + 101) as u8));
    env.set_fix::<u8>(this_ + 101, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = ((env.fix::<u8>(this_ + 100) as u8) + (env.fix::<u8>(other + 100) as u8));
    env.set_fix::<u8>(this_ + 100, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = ((env.fix::<u16>(this_ + 74) as u16) + (env.fix::<u16>(other + 74) as u16));
    env.set_fix::<u16>(this_ + 74, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<i32>(other + 68);
    env.set_fix::<i32>(this_ + 68, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = env.fix::<i32>(other + 64);
    env.set_fix::<i32>(this_ + 64, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.fix::<i32>(other + 60);
    env.set_fix::<i32>(this_ + 60, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.fix::<i32>(other + 56);
    env.set_fix::<i32>(this_ + 56, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = env.fix::<i32>(other + 96);
    env.set_fix::<i32>(this_ + 96, __t8);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<f32>(((this_ + 96) as u32)) as f64) < (env.fix::<f32>(((other + 96) as u32)) as f64)) { 8 } else { 3 };
    }
    10 => {
    let __t9 = env.fix::<i32>(other + 88);
    env.set_fix::<i32>(this_ + 88, __t9);
    __pc = 9;
    }
    11 => {
    __pc = if ((env.fix::<f32>(((this_ + 88) as u32)) as f64) < (env.fix::<f32>(((other + 88) as u32)) as f64)) { 10 } else { 9 };
    }
    12 => {
    let __t10 = env.fix::<i32>(other + 84);
    env.set_fix::<i32>(this_ + 84, __t10);
    __pc = 11;
    }
    13 => {
    __pc = if ((env.fix::<f32>(((this_ + 84) as u32)) as f64) < (env.fix::<f32>(((other + 84) as u32)) as f64)) { 12 } else { 11 };
    }
    14 => {
    let __t11 = env.fix::<i32>(other + 52);
    env.set_fix::<i32>(this_ + 52, __t11);
    __pc = 13;
    }
    15 => {
    let __t12 = env.fix::<i32>(other + 48);
    env.set_fix::<i32>(this_ + 48, __t12);
    __pc = 14;
    }
    16 => {
    let __t13 = env.fix::<i32>(other + 44);
    env.set_fix::<i32>(this_ + 44, __t13);
    __pc = 15;
    }
    17 => {
    let __t14 = env.fix::<i32>(other + 40);
    env.set_fix::<i32>(this_ + 40, __t14);
    __pc = 16;
    }
    18 => {
    let __t15 = env.fix::<i32>(other + 76);
    env.set_fix::<i32>(this_ + 76, __t15);
    __pc = 17;
    }
    19 => {
    __pc = if ((env.fix::<f32>(((this_ + 76) as u32)) as f64) < (env.fix::<f32>(((other + 76) as u32)) as f64)) { 18 } else { 13 };
    }
    20 => {
    let __t16 = env.fix::<i32>(other + 36);
    env.set_fix::<i32>(this_ + 36, __t16);
    __pc = 19;
    }
    21 => {
    let __t17 = env.fix::<i32>(other + 32);
    env.set_fix::<i32>(this_ + 32, __t17);
    __pc = 20;
    }
    22 => {
    let __t18 = env.fix::<i32>(other + 28);
    env.set_fix::<i32>(this_ + 28, __t18);
    __pc = 21;
    }
    23 => {
    let __t19 = env.fix::<i32>(other + 24);
    env.set_fix::<i32>(this_ + 24, __t19);
    __pc = 22;
    }
    24 => {
    let __t20 = env.fix::<i32>(other + 80);
    env.set_fix::<i32>(this_ + 80, __t20);
    __pc = 23;
    }
    25 => {
    __pc = if ((env.fix::<f32>(((this_ + 80) as u32)) as f64) < (env.fix::<f32>(((other + 80) as u32)) as f64)) { 24 } else { 19 };
    }
    26 => {
    let __t21 = env.fix::<i32>(other + 4);
    env.set_fix::<i32>(this_ + 4, __t21);
    __pc = 25;
    }
    27 => {
    __pc = if ((env.fix::<i32>(this_ + 4) as i32) < (env.fix::<i32>(other + 4) as i32)) { 26 } else { 25 };
    }
    _ => { break; }
    }
    }
}
