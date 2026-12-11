pub fn g005d3ca0_m_FUN_005cc130_1(env: &mut Env, this_: u32, p: u32) -> u32 {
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

pub fn g005d3ca0_m_FUN_005d3ca0_0(env: &mut Env, this_: u32, node: u32) -> () {
    let mut link: u32 = 0;
    let mut key: f32 = 0.0;
    let mut current: u32 = 0;
    let mut currentKey: f32 = 0.0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = node;
    env.set_fix::<u32>(link, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = link;
    env.set_fix::<u32>(node + 88, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<u32>(link);
    env.set_fix::<u32>(node + 92, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (node + 92);
    env.set_fix::<u32>(env.fix::<u32>(link) + 88, __t4);
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(link) != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    __pc = if (env.fix::<u32>(link) != PTR_NULL) { 11 } else { 5 };
    }
    7 => {
    let __t5 = (current + 92);
    link = __t5;
    __pc = 6;
    }
    8 => {
    __pc = 5;
    }
    9 => {
    __pc = if (!((currentKey as f64) < (key as f64))) { 8 } else { 7 };
    }
    10 => {
    currentKey = (env.x87_add((env.fix::<f32>(current + 4) as f64), (env.fix::<f32>(current + 0) as f64)) as f32);
    __pc = 9;
    }
    11 => {
    current = env.fix::<u32>(link);
    __pc = 10;
    }
    12 => {
    key = (env.x87_add((env.fix::<f32>(node + 4) as f64), (env.fix::<f32>(node + 0) as f64)) as f32);
    __pc = 11;
    }
    13 => {
    __pc = if (env.fix::<u32>(link) != PTR_NULL) { 12 } else { 3 };
    }
    14 => {
    link = ((this_ + 4) + ((g005d3ca0_m_FUN_005cc130_1(env, this_, (node as u32)) as u32) * 4));
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
