pub fn g0057acd0_m_FUN_0057acd0_0(env: &mut Env, this_: u32, enabled: bool) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<i32>(this_ + 280) as i32) & ((!8) as i32));
    env.set_fix::<i32>(this_ + 280, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(this_ + 272, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((!enabled) || (!(env.fix::<i32>(this_ + 20) != 0))) { 2 } else { 0 };
    }
    4 => {
    return;
    __pc = 3;
    }
    5 => {
    let __t3 = ((env.fix::<i32>(this_ + 280) as i32) | (8 as i32));
    env.set_fix::<i32>(this_ + 280, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = env.fix::<f32>(this_ + 244);
    env.set_fix::<f32>(this_ + 272, __t4);
    __pc = 5;
    }
    7 => {
    __pc = if ((enabled && (env.fix::<i32>(this_ + 20) != 0)) && (!(((env.fix::<i32>(this_ + 280) as i32) & (8 as i32)) != 0))) { 6 } else { 3 };
    }
    _ => { break; }
    }
    }
}
