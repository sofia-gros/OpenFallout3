pub fn g0050c4b0_m_Find_1(env: &mut Env, threshold: f32, count: u32) -> u32 {
    let mut result: u32 = 0;
    let mut i: u32 = 0;
    let mut entries: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    __pc = if ((i as u32) < (count as u32)) { 9 } else { 1 };
    }
    3 => {
    i = ((i) + 1);
    __pc = 2;
    }
    4 => {
    let __t1 = item;
    result = __t1;
    __pc = 3;
    }
    5 => {
    __pc = if ((item != PTR_NULL) && (((env.fix::<u32>(item + 24) as f32) as f64) <= (threshold as f64))) { 4 } else { 3 };
    }
    6 => {
    item = env.fix::<u32>(entries + ((i as u32) * 4));
    __pc = 5;
    }
    7 => {
    __pc = if ((i as u32) < (count as u32)) { 6 } else { 3 };
    }
    8 => {
    __pc = 1;
    }
    9 => {
    __pc = if (result != PTR_NULL) { 8 } else { 7 };
    }
    10 => {
    entries = (env.gptr(441) as u32);
    __pc = 9;
    }
    11 => {
    __pc = if ((i as u32) < (count as u32)) { 10 } else { 1 };
    }
    12 => {
    i = (0 as u32);
    __pc = 11;
    }
    13 => {
    result = (0 as u32);
    __pc = 12;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g0050c4b0_fn_0(env: &mut Env, threshold: f32) -> u32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return g0050c4b0_m_Find_1(env, threshold, env.g::<u32>(442));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
