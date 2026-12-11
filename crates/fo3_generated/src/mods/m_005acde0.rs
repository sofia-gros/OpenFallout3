pub fn g005acde0_m_SetValue_1(env: &mut Env, this_: u32, v: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = v;
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    return;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<i8>(this_ + 0) as i32) == ((-1) as i32)) || ((env.fix::<i8>(this_ + 0) as i32) == (1 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g005acde0_m_GetValue_2(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>(this_ + 4);
    __pc = 0;
    }
    2 => {
    return 0;
    __pc = 1;
    }
    3 => {
    __pc = if (((env.fix::<i8>(this_ + 0) as i32) == ((-1) as i32)) || ((env.fix::<i8>(this_ + 0) as i32) == (1 as i32))) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005acde0_m_SetTypeFiveRef_3(env: &mut Env, this_: u32, v: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (5 as i8);
    env.set_fix::<i8>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g005acde0_m_GetTypeFiveRef_4(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(this_ + 8);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i8>(this_ + 0) as i32) == (5 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005acde0_m_SetTypeFourRef_5(env: &mut Env, this_: u32, v: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (4 as i8);
    env.set_fix::<i8>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g005acde0_m_GetTypeFourRef_6(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(this_ + 8);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i8>(this_ + 0) as i32) == (4 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005acde0_m_SetTypeOneRef_7(env: &mut Env, this_: u32, v: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as i8);
    env.set_fix::<i8>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g005acde0_m_GetTypeOneRef_8(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(this_ + 8);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i8>(this_ + 0) as i32) == (1 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005acde0_m_SetRef_9(env: &mut Env, this_: u32, v: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as i8);
    env.set_fix::<i8>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = v;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g005acde0_m_GetRef_10(env: &mut Env, this_: u32) -> i32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 0;
    __pc = 0;
    }
    2 => {
    return env.fix::<i32>(this_ + 8);
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i8>(this_ + 0) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}

pub fn g005acde0_m_SetType_11(env: &mut Env, this_: u32, t: i32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 8, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 4, __t3);
    __pc = 4;
    }
    6 => {
    let __sw: i64 = ((t as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 5 } else if __sw == ((0 as i64) as i64) { 2 } else if __sw == ((2 as i64) as i64) { 2 } else if __sw == ((3 as i64) as i64) { 2 } else if __sw == ((4 as i64) as i64) { 2 } else if __sw == ((5 as i64) as i64) { 2 } else if __sw == ((6 as i64) as i64) { 2 } else { 0 };
    }
    7 => {
    let __t4 = (t as i8);
    env.set_fix::<i8>(this_ + 0, __t4);
    __pc = 6;
    }
    8 => {
    return;
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<i8>(this_ + 0) as i32) == (t as i32)) { 8 } else { 7 };
    }
    _ => { break; }
    }
    }
}

pub fn g005acde0_m_FUN_005acde0_0(env: &mut Env, this_: u32, src: u32, force: bool) -> () {
    let mut __pc: u32 = 21;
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
    __pc = 0;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 0;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 0;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    __pc = 0;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    __pc = 0;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    16 => {
    let __sw: i64 = ((env.fix::<i8>(this_ + 0) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 15 } else if __sw == ((1 as i64) as i64) { 12 } else if __sw == ((4 as i64) as i64) { 10 } else if __sw == ((5 as i64) as i64) { 7 } else if __sw == ((2 as i64) as i64) { 4 } else if __sw == ((3 as i64) as i64) { 4 } else if __sw == ((7 as i64) as i64) { 4 } else if __sw == ((6 as i64) as i64) { 2 } else { 0 };
    }
    17 => {
    __pc = 16;
    }
    18 => {
    return;
    __pc = 17;
    }
    19 => {
    __pc = if ((!force) && ((env.fix::<i8>(src + 0) as i32) == ((-1) as i32))) { 18 } else { 17 };
    }
    20 => {
    return;
    __pc = 19;
    }
    21 => {
    __pc = if (!(src != PTR_NULL)) { 20 } else { 19 };
    }
    _ => { break; }
    }
    }
}
