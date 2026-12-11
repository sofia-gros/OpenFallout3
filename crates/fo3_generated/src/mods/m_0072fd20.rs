pub fn g0072fd20_m_FUN_0072fd20_0(env: &mut Env, this_: u32, unused: i32, flag: u8) -> () {
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(this_ + 992, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<f32>(this_ + 992) as f64) >= (1.0f64 as f64)) { 1 } else { 0 };
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 996, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (if (flag != 0) { 3 } else { 1 });
    env.set_fix::<i32>(this_ + 988, __t3);
    __pc = 3;
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    __pc = if (((env.fix::<i32>(this_ + 988) as i32) == (6 as i32)) || ((env.fix::<i32>(this_ + 988) as i32) == (5 as i32))) { 5 } else { 4 };
    }
    _ => { break; }
    }
    }
}
