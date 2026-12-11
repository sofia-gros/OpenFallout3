pub fn g00b6f4a0_m_CopySourceValues_0(env: &mut Env, this_: u32, afSource: u32) -> () {
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(afSource + ((3 as u32) * 4));
    env.set_fix::<f32>(this_ + 124, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<f32>(this_ + 124) as f64) != (-(1.0f32 as f64))) { 1 } else { 0 };
    }
    3 => {
    let __t2 = env.fix::<f32>(afSource + ((2 as u32) * 4));
    env.set_fix::<f32>(this_ + 120, __t2);
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<f32>(this_ + 120) as f64) != (-(1.0f32 as f64))) { 3 } else { 2 };
    }
    5 => {
    let __t3 = env.fix::<f32>(afSource + ((1 as u32) * 4));
    env.set_fix::<f32>(this_ + 116, __t3);
    __pc = 4;
    }
    6 => {
    __pc = if ((env.fix::<f32>(this_ + 116) as f64) != (-(1.0f32 as f64))) { 5 } else { 4 };
    }
    7 => {
    let __t4 = env.fix::<f32>(afSource + ((0 as u32) * 4));
    env.set_fix::<f32>(this_ + 112, __t4);
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<f32>(this_ + 112) as f64) != (-(1.0f32 as f64))) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
}
