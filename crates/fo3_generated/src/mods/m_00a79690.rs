pub fn g00a79690_fn_0(env: &mut Env, flags: u32, both: bool, pJacA: u32, pJacB: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 34;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t2 = i;
    i = ((__t2) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (6 as i32)) { 3 } else { 0 };
    }
    3 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(((pJacB + 96) + ((i as u32) * 16)) + 8, __t1);
    __pc = 1;
    }
    4 => {
    i = 0;
    __pc = 2;
    }
    5 => {
    __pc = if both { 4 } else { 0 };
    }
    6 => {
    let __t3 = 1.0f32;
    env.set_fix::<f32>(((pJacA + 96) + ((5 as u32) * 16)) + 8, __t3);
    __pc = 5;
    }
    7 => {
    let __t5 = i;
    i = ((__t5) + 1);
    __pc = 8;
    }
    8 => {
    __pc = if ((i as i32) < (6 as i32)) { 9 } else { 6 };
    }
    9 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(((pJacA + 96) + ((i as u32) * 16)) + 8, __t4);
    __pc = 7;
    }
    10 => {
    i = 0;
    __pc = 8;
    }
    11 => {
    __pc = if (((env.fix::<u8>(flags) as i32) & (48 as i32)) != 0) { 10 } else { 0 };
    }
    12 => {
    let __t7 = i;
    i = ((__t7) + 1);
    __pc = 13;
    }
    13 => {
    __pc = if ((i as i32) < (6 as i32)) { 14 } else { 11 };
    }
    14 => {
    let __t6 = 0.0f32;
    env.set_fix::<f32>(((pJacB + 96) + ((i as u32) * 16)) + 4, __t6);
    __pc = 12;
    }
    15 => {
    i = 0;
    __pc = 13;
    }
    16 => {
    __pc = if both { 15 } else { 11 };
    }
    17 => {
    let __t8 = 1.0f32;
    env.set_fix::<f32>(((pJacA + 96) + ((4 as u32) * 16)) + 4, __t8);
    __pc = 16;
    }
    18 => {
    let __t10 = i;
    i = ((__t10) + 1);
    __pc = 19;
    }
    19 => {
    __pc = if ((i as i32) < (6 as i32)) { 20 } else { 17 };
    }
    20 => {
    let __t9 = 0.0f32;
    env.set_fix::<f32>(((pJacA + 96) + ((i as u32) * 16)) + 4, __t9);
    __pc = 18;
    }
    21 => {
    i = 0;
    __pc = 19;
    }
    22 => {
    __pc = if (((env.fix::<u8>(flags) as i32) & (12 as i32)) != 0) { 21 } else { 11 };
    }
    23 => {
    let __t12 = i;
    i = ((__t12) + 1);
    __pc = 24;
    }
    24 => {
    __pc = if ((i as i32) < (6 as i32)) { 25 } else { 22 };
    }
    25 => {
    let __t11 = 0.0f32;
    env.set_fix::<f32>(((pJacB + 96) + ((i as u32) * 16)) + 0, __t11);
    __pc = 23;
    }
    26 => {
    i = 0;
    __pc = 24;
    }
    27 => {
    __pc = if both { 26 } else { 22 };
    }
    28 => {
    let __t13 = 1.0f32;
    env.set_fix::<f32>(((pJacA + 96) + ((3 as u32) * 16)) + 0, __t13);
    __pc = 27;
    }
    29 => {
    let __t15 = i;
    i = ((__t15) + 1);
    __pc = 30;
    }
    30 => {
    __pc = if ((i as i32) < (6 as i32)) { 31 } else { 28 };
    }
    31 => {
    let __t14 = 0.0f32;
    env.set_fix::<f32>(((pJacA + 96) + ((i as u32) * 16)) + 0, __t14);
    __pc = 29;
    }
    32 => {
    i = 0;
    __pc = 30;
    }
    33 => {
    __pc = if (((env.fix::<u8>(flags) as i32) & (3 as i32)) != 0) { 32 } else { 22 };
    }
    34 => {
    __pc = if (env.fix::<u8>(flags) != 0) { 33 } else { 0 };
    }
    _ => { break; }
    }
    }
}
