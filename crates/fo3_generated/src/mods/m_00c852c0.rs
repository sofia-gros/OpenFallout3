pub fn g00c852c0_fn_2(env: &mut Env, d: u32, s: u32) -> () {
    let mut df: u32 = 0;
    let mut sf: u32 = 0;
    let mut n: i32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u32>(s + 68);
    env.set_fix::<u32>(d + 68, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<u32>(s + 64);
    env.set_fix::<u32>(d + 64, __t2);
    __pc = 1;
    }
    3 => {
    n = ((n) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((n as i32) < (10 as i32)) { 5 } else { 2 };
    }
    5 => {
    let __t3 = env.fix::<i32>((s + 24) + ((n as u32) * 4));
    env.set_fix::<i32>(((d + 24) + ((n as u32) * 4)), __t3);
    __pc = 3;
    }
    6 => {
    n = 0;
    __pc = 4;
    }
    7 => {
    let __t4 = env.fix::<i32>(s + 20);
    env.set_fix::<i32>(d + 20, __t4);
    __pc = 6;
    }
    8 => {
    let __t5 = env.fix::<f32>(sf + ((4 as u32) * 4));
    env.set_fix::<f32>((df + ((4 as u32) * 4)), __t5);
    __pc = 7;
    }
    9 => {
    let __t6 = env.fix::<f32>(sf + ((3 as u32) * 4));
    env.set_fix::<f32>((df + ((3 as u32) * 4)), __t6);
    __pc = 8;
    }
    10 => {
    let __t7 = env.fix::<f32>(sf + ((2 as u32) * 4));
    env.set_fix::<f32>((df + ((2 as u32) * 4)), __t7);
    __pc = 9;
    }
    11 => {
    let __t8 = env.fix::<f32>(sf + ((1 as u32) * 4));
    env.set_fix::<f32>((df + ((1 as u32) * 4)), __t8);
    __pc = 10;
    }
    12 => {
    let __t9 = env.fix::<f32>(sf + ((0 as u32) * 4));
    env.set_fix::<f32>((df + ((0 as u32) * 4)), __t9);
    __pc = 11;
    }
    13 => {
    sf = (s as u32);
    __pc = 12;
    }
    14 => {
    df = (d as u32);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}

pub fn g00c852c0_fn_1(env: &mut Env, a: u32, b: u32) -> () {
    let t: u32 = env.alloc(80);
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00c852c0_fn_3(env: &mut Env, a: u32, b: u32) -> bool {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((env.fix::<f32>(a + 16) as f64) < (env.fix::<f32>(b + 16) as f64));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00c852c0_m_Item_4(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (-1);
    env.set_fix::<i32>(((this_ + 24) + ((2 as u32) * 4)), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}

pub fn g00c852c0_fn_0(env: &mut Env, arr: u32, low: i32, high: i32, a4: i32) -> () {
    let mut i: i32 = 0;
    let mut j: i32 = 0;
    let pivot: u32 = env.alloc(80);
    let mut __pc: u32 = 20;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((i as i32) < (high as i32)) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if ((low as i32) < (j as i32)) { 3 } else { 2 };
    }
    5 => {
    __pc = if ((i as i32) <= (j as i32)) { 15 } else { 4 };
    }
    6 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 5;
    }
    7 => {
    let __t2 = j;
    j = ((__t2) - 1);
    __pc = 6;
    }
    8 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 5;
    }
    9 => {
    let __t4 = j;
    j = ((__t4) - 1);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    __pc = if ((j as i32) == (i as i32)) { 7 } else { 10 };
    }
    12 => {
    __pc = if ((j as i32) >= (i as i32)) { 11 } else { 5 };
    }
    13 => {
    __pc = if g00c852c0_fn_3(env, pivot, (arr + ((j as u32) * 80))) { 14 } else { 12 };
    }
    14 => {
    let __t5 = j;
    j = ((__t5) - 1);
    __pc = 13;
    }
    15 => {
    __pc = if g00c852c0_fn_3(env, (arr + ((i as u32) * 80)), pivot) { 16 } else { 13 };
    }
    16 => {
    let __t6 = i;
    i = ((__t6) + 1);
    __pc = 15;
    }
    17 => {
    __pc = 15;
    }
    18 => {
    g00c852c0_m_Item_4(env, pivot);
    __pc = 17;
    }
    19 => {
    j = high;
    __pc = 18;
    }
    20 => {
    i = low;
    __pc = 19;
    }
    _ => { break; }
    }
    }
}
