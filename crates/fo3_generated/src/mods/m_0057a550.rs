pub fn g0057a550_m_FUN_0057a550_0(env: &mut Env, this_: u32) -> f32 {
    let mut value: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.g::<f32>(85);
    __pc = 0;
    }
    2 => {
    let __t1 = ((env.fix::<u32>(this_ + 280) as u32) & ((!4096 as u32) as u32));
    env.set_fix::<u32>(this_ + 280, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = (if ((value as f64) < (env.g::<f64>(72) as f64)) { (0 as f32) } else { value });
    env.set_g::<f32>(85, __t2);
    __pc = 2;
    }
    4 => {
    value = (env.x87_sub((env.g::<f32>(84) as f64), (env.g::<f32>(80) as f64)) as f32);
    __pc = 3;
    }
    5 => {
    let __t3 = ((env.fix::<u32>(this_ + 280) as u32) & ((!256 as u32) as u32));
    env.set_fix::<u32>(this_ + 280, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = (((env.fix::<u8>(env.fix::<u32>(this_ + 12) + 80) as f64) / (env.g::<f64>(81) as f64)) as f32);
    env.set_g::<f32>(84, __t4);
    __pc = 5;
    }
    7 => {
    __pc = if ((((env.fix::<u32>(this_ + 280) as u32) & (256 as u32)) != 0) && (env.fix::<u32>(this_ + 12) != PTR_NULL)) { 6 } else { 4 };
    }
    8 => {
    __pc = if (((env.fix::<u32>(this_ + 280) as u32) & (4096 as u32)) != 0) { 7 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0.0;
}
