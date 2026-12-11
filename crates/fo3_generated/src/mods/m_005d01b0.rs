pub fn g005d01b0_m_FUN_005cc250_1(env: &mut Env, this_: u32, input: u32) -> bool {
    let origin: u32 = env.alloc(12);
    let current: u32 = env.alloc(12);
    let delta: u32 = env.alloc(12);
    let mut horizontal: f32 = 0.0;
    let mut vertical: f32 = 0.0;
    let mut __pc: u32 = 19;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((env.fix::<u32>(input + 8) as u32) == (env.fix::<u32>(this_ + 8304) as u32)) && ((env.fix::<u16>(input + 12) as u16) == (env.fix::<u16>(this_ + 8308) as u16)));
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((vertical as f64) < (horizontal as f64)) { 2 } else { 1 };
    }
    4 => {
    vertical = (env.x87_mul((env.fix::<f32>(delta + 8) as f64), (env.fix::<f32>(delta + 8) as f64)) as f32);
    __pc = 3;
    }
    5 => {
    __pc = if ((horizontal as f64) < (((((env.fix::<f32>(env.fix::<u32>(this_ + 8280) + 116) as f64) * (0.25f64 as f64)) as f64) * (env.fix::<f32>(env.fix::<u32>(this_ + 8280) + 116) as f64)) as f64)) { 4 } else { 1 };
    }
    6 => {
    horizontal = (env.x87_add(env.x87_mul((env.fix::<f32>(delta + 0) as f64), (env.fix::<f32>(delta + 0) as f64)), env.x87_mul((env.fix::<f32>(delta + 4) as f64), (env.fix::<f32>(delta + 4) as f64))) as f32);
    __pc = 5;
    }
    7 => {
    let __t1 = (env.x87_sub((env.fix::<f32>(current + 8) as f64), (env.fix::<f32>(origin + 8) as f64)) as f32);
    env.set_fix::<f32>(delta + 8, __t1);
    __pc = 6;
    }
    8 => {
    let __t2 = (env.x87_sub((env.fix::<f32>(current + 4) as f64), (env.fix::<f32>(origin + 4) as f64)) as f32);
    env.set_fix::<f32>(delta + 4, __t2);
    __pc = 7;
    }
    9 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(current + 0) as f64), (env.fix::<f32>(origin + 0) as f64)) as f32);
    env.set_fix::<f32>(delta + 0, __t3);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    let __t4 = env.fix::<f32>((this_ + 8312) + 8);
    env.set_fix::<f32>(current + 8, __t4);
    __pc = 10;
    }
    12 => {
    let __t5 = env.fix::<f32>((this_ + 8312) + 4);
    env.set_fix::<f32>(current + 4, __t5);
    __pc = 11;
    }
    13 => {
    let __t6 = env.fix::<f32>((this_ + 8312) + 0);
    env.set_fix::<f32>(current + 0, __t6);
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    let __t7 = env.fix::<f32>((input + 16) + 8);
    env.set_fix::<f32>(origin + 8, __t7);
    __pc = 14;
    }
    16 => {
    let __t8 = env.fix::<f32>((input + 16) + 4);
    env.set_fix::<f32>(origin + 4, __t8);
    __pc = 15;
    }
    17 => {
    let __t9 = env.fix::<f32>((input + 16) + 0);
    env.set_fix::<f32>(origin + 0, __t9);
    __pc = 16;
    }
    18 => {
    __pc = 17;
    }
    19 => {
    __pc = if ((env.fix::<u32>(this_ + 8280) != PTR_NULL) && ((env.fix::<f32>(env.fix::<u32>(this_ + 8280) + 104) as f64) > (100.0f64 as f64))) { 18 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g005d01b0_m_FUN_005d01b0_0(env: &mut Env, this_: u32, a: i32) -> bool {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g005d01b0_m_FUN_005cc250_1(env, this_, (a as u32));
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<u8>(this_ + 8360) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}
