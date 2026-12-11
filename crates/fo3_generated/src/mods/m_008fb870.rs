pub fn g008fb870_m_GetA_1(env: &mut Env, this_: u32) -> u32 {
    let mut r: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + 24);
    r = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u32);
    r = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008fb870_m_GetOther_2(env: &mut Env, this_: u32) -> u32 {
    let mut r: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(env.fix::<u32>(this_ + 8) + 28);
    r = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = (0 as u32);
    r = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((this_ != PTR_NULL) && (env.fix::<u32>(this_ + 8) != PTR_NULL)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g008fb870_m_GetResultValue_0(env: &mut Env, this_: u32, c: i8) -> i32 {
    let mut y: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return ((if (y != PTR_NULL) { env.fix::<u32>(y + 12) } else { (0 as u32) }) as i32);
    __pc = 0;
    }
    2 => {
    let __t1 = g008fb870_m_GetA_1(env, this_);
    y = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = g008fb870_m_GetOther_2(env, this_);
    y = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if (((c as i32) == (65 as i32)) || ((c as i32) == (97 as i32))) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return 0;
}
