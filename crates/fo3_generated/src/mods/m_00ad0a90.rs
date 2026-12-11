pub fn g00ad0a90_m_Set_1(env: &mut Env, this_: u32, mut f: f32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = f;
    env.set_fix::<f32>(this_ + 92, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 1.0f32;
    f = __t2;
    __pc = 1;
    }
    3 => {
    __pc = if ((1.0f64 as f64) < (f as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t3 = 0.0f32;
    f = __t3;
    __pc = 3;
    }
    5 => {
    __pc = if ((0.0f64 as f64) > (f as f64)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
}

pub fn g00ad0a90_m_SetModValue_0(env: &mut Env, this_: u32, fValue: f32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
