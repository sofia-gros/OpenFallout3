pub fn g00755380_m_SetAlpha_1(env: &mut Env, this_: u32, a: f32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 28, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((a as f64) < (0.0f32 as f64)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = a;
    env.set_fix::<f32>(this_ + 28, __t2);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00755380_m_FUN_00755380_0(env: &mut Env, this_: u32, idx: i32, item: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (item != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    let __t1 = item;
    env.set_fix::<u32>(((this_ + 452) + ((idx as u32) * 4)), __t1);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
