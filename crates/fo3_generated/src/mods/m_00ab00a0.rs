pub fn g00ab00a0_m_FUN_00ab00a0_0(env: &mut Env, this_: u32, mut angle: f32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_to_i64(((angle as f64) * (1000.0f64 as f64))) as u16);
    env.set_fix::<u16>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((angle as f64) >= (env.g::<f32>(140) as f64)) { 3 } else { 1 };
    }
    3 => {
    let __t2 = (env.x87_sub((angle as f64), (env.g::<f32>(140) as f64)) as f32);
    angle = __t2;
    __pc = 2;
    }
    4 => {
    __pc = if ((angle as f64) < (0.0f32 as f64)) { 5 } else { 2 };
    }
    5 => {
    let __t3 = (env.x87_add((angle as f64), (env.g::<f32>(140) as f64)) as f32);
    angle = __t3;
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
