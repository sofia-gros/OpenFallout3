pub fn g005af3c0_m_FUN_005af3c0_0(env: &mut Env, this_: u32, mut delta: f32) -> bool {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<f32>(this_ + 16) as f64) > (env.fix::<f32>(this_ + 8) as f64)) { 2 } else { 1 };
    }
    4 => {
    let __t1 = delta;
    env.set_fix::<f32>(this_ + 16, __t1);
    __pc = 3;
    }
    5 => {
    let __t2 = (env.x87_add((delta as f64), (env.fix::<f32>(this_ + 16) as f64)) as f32);
    delta = __t2;
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}
