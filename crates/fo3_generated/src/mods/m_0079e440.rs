pub fn g0079e440_m_FUN_0079e440_0(env: &mut Env, this_: u32, id: i32, t: f32) -> bool {
    let mut age: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    __pc = if ((age as f64) > (t as f64)) { 2 } else { 1 };
    }
    4 => {
    age = (env.x87_sub((env.g::<f32>(25) as f64), (env.fix::<f32>(this_ + 68) as f64)) as f32);
    __pc = 3;
    }
    5 => {
    return true;
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<i32>(this_ + 64) as i32) != (id as i32)) { 5 } else { 4 };
    }
    7 => {
    return true;
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<f32>(this_ + 68) as f64) == (0.0f32 as f64)) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
    return false;
}
