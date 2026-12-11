pub fn g007ace20_fn_1(env: &mut Env, type_: i32) -> f32 {
    let mut f: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return f;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = env.g::<f32>(36);
    f = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = env.g::<f32>(36);
    f = __t2;
    __pc = 4;
    }
    6 => {
    let __sw: i64 = ((type_ as i64) as i64);
    __pc = if __sw == ((17 as i64) as i64) { 5 } else if __sw == ((18 as i64) as i64) { 3 } else { 1 };
    }
    7 => {
    f = 0.0f32;
    __pc = 6;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g007ace20_m_FUN_007ace20_0(env: &mut Env, this_: u32, key: i32) -> () {
    let mut i: u32 = 0;
    let mut f: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u32) < (2 as u32)) { 7 } else { 0 };
    }
    3 => {
    return;
    __pc = 1;
    }
    4 => {
    let __t1 = f;
    env.set_fix::<f32>(((this_ + 420) + ((i as u32) * 8)) + 4, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = env.g::<f32>(9);
    env.set_fix::<f32>(((this_ + 420) + ((i as u32) * 8)) + 0, __t2);
    __pc = 4;
    }
    6 => {
    f = g007ace20_fn_1(env, (((i as u32) + (17 as u32)) as i32));
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<i32>((this_ + 412) + ((i as u32) * 4)) as i32) == (key as i32)) { 6 } else { 1 };
    }
    8 => {
    i = (0 as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
