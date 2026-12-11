pub fn g00c307e0_m_FUN_00c307e0_0(env: &mut Env, this_: u32, value: f32) -> () {
    let mut pTarget: u32 = 0;
    let mut clamped: f32 = 0.0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = clamped;
    env.set_fix::<f32>(pTarget + 88, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 1.0f32;
    clamped = __t2;
    __pc = 1;
    }
    3 => {
    __pc = if ((1.0f64 as f64) < (clamped as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t3 = 0.0f32;
    clamped = __t3;
    __pc = 3;
    }
    5 => {
    __pc = if ((0.0f64 as f64) > (clamped as f64)) { 4 } else { 3 };
    }
    6 => {
    clamped = value;
    __pc = 5;
    }
    7 => {
    pTarget = env.fix::<u32>(this_ + 60);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
