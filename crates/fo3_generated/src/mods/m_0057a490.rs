pub fn g0057a490_m_FUN_0057a490_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(117);
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) & ((!512 as u32) as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = ((((env.fix::<u8>(env.fix::<u32>(this_ + 12) + 81) as f32) as f64) / (env.g::<f64>(118) as f64)) as f32);
    env.set_g::<f32>(117, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if (((((env.fix::<u32>(this_ + 280) as u32) & (512 as u32)) as u32) != (0 as u32)) && (env.fix::<u32>(this_ + 12) != 0)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
