pub fn g0057a450_m_FUN_0057a450_0(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(84);
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) & ((!256) as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (((env.fix::<u8>(env.fix::<u32>(this_ + 12) + 80) as f64) / (6.0f64 as f64)) as f32);
    env.set_g::<f32>(84, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if ((((env.fix::<u32>(this_ + 280) as u32) & (256 as u32)) != 0) && (env.fix::<u32>(this_ + 12) != PTR_NULL)) { 3 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
