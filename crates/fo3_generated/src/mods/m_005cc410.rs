pub fn g005cc410_m_FUN_005cc130_1(env: &mut Env, this_: u32, p: u32) -> u32 {
    let mut total: f32 = 0.0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (env.x87_to_i64(((((total as f64) * (19.0f64 as f64)) as f64) / (env.fix::<f32>(this_ + 0) as f64))) as u32);
    __pc = 0;
    }
    2 => {
    return (19 as u32);
    __pc = 1;
    }
    3 => {
    __pc = if ((total as f64) >= (env.fix::<f32>(this_ + 0) as f64)) { 2 } else { 1 };
    }
    4 => {
    total = (env.x87_add((env.fix::<f32>(p + 0) as f64), (env.fix::<f32>(p + 4) as f64)) as f32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005cc410_m_FUN_005cc410_0(env: &mut Env, this_: u32, node: u32) -> () {
    let mut slot: u32 = 0;
    let mut key: f32 = 0.0;
    let mut other: f32 = 0.0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = node;
    env.set_fix::<u32>(slot, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = slot;
    env.set_fix::<u32>(node + 44, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>(slot);
    env.set_fix::<u32>(node + 48, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (node + 48);
    env.set_fix::<u32>(env.fix::<u32>(slot) + 44, __t4);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(slot) != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    __pc = if (env.fix::<u32>(slot) != PTR_NULL) { 10 } else { 5 };
    }
    7 => {
    let __t5 = (env.fix::<u32>(slot) + 48);
    slot = __t5;
    __pc = 6;
    }
    8 => {
    __pc = 5;
    }
    9 => {
    __pc = if (!((other as f64) < (key as f64))) { 8 } else { 7 };
    }
    10 => {
    other = (env.x87_add((env.fix::<f32>(env.fix::<u32>(slot) + 4) as f64), (env.fix::<f32>(env.fix::<u32>(slot) + 0) as f64)) as f32);
    __pc = 9;
    }
    11 => {
    key = (env.x87_add((env.fix::<f32>(node + 4) as f64), (env.fix::<f32>(node + 0) as f64)) as f32);
    __pc = 10;
    }
    12 => {
    __pc = if (env.fix::<u32>(slot) != PTR_NULL) { 11 } else { 3 };
    }
    13 => {
    slot = ((this_ + 4) + ((g005cc410_m_FUN_005cc130_1(env, this_, (node as u32)) as u32) * 4));
    __pc = 12;
    }
    _ => { break; }
    }
    }
}
