pub fn g00861b00_m_FindRangeIndex_0(env: &mut Env, this_: u32, object: u32, unused: f32) -> i32 {
    let vOffset: u32 = env.alloc(12);
    let r: u32 = env.alloc(12);
    let mut distance: f32 = 0.0;
    let mut i: u32 = 0;
    let mut range: u32 = 0;
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as u32) < (env.fix::<u32>(this_ + 32) as u32)) { 8 } else { 1 };
    }
    4 => {
    return (i as i32);
    __pc = 2;
    }
    5 => {
    __pc = if ((env.fix::<f32>(range + 12) as f64) > (distance as f64)) { 4 } else { 2 };
    }
    6 => {
    __pc = 2;
    }
    7 => {
    __pc = if (!((env.fix::<f32>(range + 8) as f64) <= (distance as f64))) { 6 } else { 5 };
    }
    8 => {
    range = env.ptr_add(env.fix::<u32>(this_ + 36), (((i as i64)) * 16));
    __pc = 7;
    }
    9 => {
    i = (0 as u32);
    __pc = 3;
    }
    10 => {
    let __t1 = (distance).abs();
    distance = __t1;
    __pc = 9;
    }
    11 => {
    let __t2 = (env.x87_mul((distance as f64), (env.fix::<f32>(object + 272) as f64)) as f32);
    distance = __t2;
    __pc = 10;
    }
    12 => {
    distance = (env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(r + 4) as f64), (env.fix::<f32>(vOffset + 4) as f64)), env.x87_mul((env.fix::<f32>(r + 0) as f64), (env.fix::<f32>(vOffset + 0) as f64))), env.x87_mul((env.fix::<f32>(r + 8) as f64), (env.fix::<f32>(vOffset + 8) as f64))) as f32);
    __pc = 11;
    }
    13 => {
    let __t3 = env.fix::<f32>(object + 128);
    env.set_fix::<f32>(r + 8, __t3);
    __pc = 12;
    }
    14 => {
    let __t4 = env.fix::<f32>(object + 116);
    env.set_fix::<f32>(r + 4, __t4);
    __pc = 13;
    }
    15 => {
    let __t5 = env.fix::<f32>(object + 104);
    env.set_fix::<f32>(r + 0, __t5);
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    let __t6 = (env.x87_sub((env.fix::<f32>(this_ + 28) as f64), (env.fix::<f32>(object + 148) as f64)) as f32);
    env.set_fix::<f32>(vOffset + 8, __t6);
    __pc = 16;
    }
    18 => {
    let __t7 = (env.x87_sub((env.fix::<f32>(this_ + 24) as f64), (env.fix::<f32>(object + 144) as f64)) as f32);
    env.set_fix::<f32>(vOffset + 4, __t7);
    __pc = 17;
    }
    19 => {
    let __t8 = (env.x87_sub((env.fix::<f32>(this_ + 20) as f64), (env.fix::<f32>(object + 140) as f64)) as f32);
    env.set_fix::<f32>(vOffset + 0, __t8);
    __pc = 18;
    }
    20 => {
    __pc = 19;
    }
    _ => { break; }
    }
    }
    return 0;
}
