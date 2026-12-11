pub fn g0057a510_m_FUN_0057a510_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(132);
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) & ((!2048 as u32) as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = ((((env.fix::<u8>(env.fix::<u32>(this_ + 12) + 83) as f64) as f64) / (env.g::<f64>(133) as f64)) as f32);
    env.set_g::<f32>(132, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 12) != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    __pc = if (((env.fix::<u32>(this_ + 280) as u32) & (2048 as u32)) != 0) { 4 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
