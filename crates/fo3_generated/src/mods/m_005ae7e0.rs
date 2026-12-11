pub fn g005ae7e0_m_FUN_005ae7e0_0(env: &mut Env, this_: u32, mut a0: i32) -> () {
    let mut idx: i32 = 0;
    let mut __pc: u32 = 22;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = 1.0f32;
    env.set_fix::<f32>(this_ + 4, __t1);
    __pc = 1;
    }
    3 => {
    __pc = if ((((env.fix::<u8>(this_ + 0) as i32) & (4 as i32)) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = (((env.fix::<u8>(this_ + 0) as i32) & (1 as i32)) as u8);
    env.set_fix::<u8>(this_ + 0, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = 40;
    env.set_fix::<i32>(this_ + 12, __t3);
    __pc = 4;
    }
    6 => {
    __pc = 0;
    }
    7 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(this_ + 4, __t4);
    __pc = 6;
    }
    8 => {
    __pc = if ((((env.fix::<u8>(this_ + 0) as i32) & (4 as i32)) as i32) == (0 as i32)) { 7 } else { 6 };
    }
    9 => {
    let __t5 = (((((env.fix::<u8>(this_ + 0) as i32) & (1 as i32)) as i32) | (32 as i32)) as u8);
    env.set_fix::<u8>(this_ + 0, __t5);
    __pc = 8;
    }
    10 => {
    __pc = 0;
    }
    11 => {
    let __t6 = 100.0f32;
    env.set_fix::<f32>(this_ + 4, __t6);
    __pc = 10;
    }
    12 => {
    __pc = if ((((env.fix::<u8>(this_ + 0) as i32) & (4 as i32)) as i32) == (0 as i32)) { 11 } else { 10 };
    }
    13 => {
    let __t7 = (((((env.fix::<u8>(this_ + 0) as i32) & (1 as i32)) as i32) | (128 as i32)) as u8);
    env.set_fix::<u8>(this_ + 0, __t7);
    __pc = 12;
    }
    14 => {
    let __sw: i64 = ((a0 as i64) as i64);
    __pc = if __sw == ((4097 as i64) as i64) { 13 } else if __sw == ((4203 as i64) as i64) { 9 } else if __sw == ((4343 as i64) as i64) { 5 } else if __sw == ((4158 as i64) as i64) { 4 } else if __sw == ((4160 as i64) as i64) { 4 } else if __sw == ((4163 as i64) as i64) { 4 } else if __sw == ((4164 as i64) as i64) { 4 } else if __sw == ((4165 as i64) as i64) { 4 } else if __sw == ((4166 as i64) as i64) { 4 } else if __sw == ((4167 as i64) as i64) { 4 } else if __sw == ((4168 as i64) as i64) { 4 } else if __sw == ((4187 as i64) as i64) { 4 } else if __sw == ((4197 as i64) as i64) { 4 } else if __sw == ((4198 as i64) as i64) { 4 } else if __sw == ((4199 as i64) as i64) { 4 } else if __sw == ((4202 as i64) as i64) { 4 } else if __sw == ((262 as i64) as i64) { 4 } else if __sw == ((4208 as i64) as i64) { 4 } else if __sw == ((4406 as i64) as i64) { 4 } else { 0 };
    }
    15 => {
    let __t8 = (idx as i16);
    env.set_fix::<i16>(((this_ + 8) as u32), __t8);
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    __pc = if (((idx as i32) >= (0 as i32)) && ((idx as i32) <= (567 as i32))) { 16 } else { 0 };
    }
    18 => {
    let __t9 = ((a0 as i32) - (4096 as i32));
    idx = __t9;
    __pc = 17;
    }
    19 => {
    let __t10 = ((a0 as i32) + (4096 as i32));
    a0 = __t10;
    __pc = 17;
    }
    20 => {
    __pc = if (((a0 as i32) >= (0 as i32)) && ((a0 as i32) <= (567 as i32))) { 19 } else { 17 };
    }
    21 => {
    __pc = if (((a0 as i32) >= (4096 as i32)) && ((a0 as i32) <= (4663 as i32))) { 18 } else { 20 };
    }
    22 => {
    idx = a0;
    __pc = 21;
    }
    _ => { break; }
    }
    }
}
