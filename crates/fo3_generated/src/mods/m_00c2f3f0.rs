pub fn g00c2f3f0_m_FUN_00c2f3f0_0(env: &mut Env, this_: u32, fValue: f32) -> () {
    let mut target: u32 = 0;
    let mut fClamped: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = fClamped;
    env.set_fix::<f32>(target + 100, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 1.0f32;
    fClamped = __t2;
    __pc = 1;
    }
    3 => {
    __pc = if ((fClamped as f64) > (env.g::<f64>(6) as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t3 = 0.0f32;
    fClamped = __t3;
    __pc = 3;
    }
    5 => {
    __pc = if ((fClamped as f64) < (env.g::<f64>(5) as f64)) { 4 } else { 3 };
    }
    6 => {
    fClamped = fValue;
    __pc = 5;
    }
    7 => {
    target = env.fix::<u32>(this_ + 60);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
