pub fn g00c2a390_m_ComputeParticleScales_0(env: &mut Env, this_: u32, arg0: u32, data: u32) -> () {
    let mut scaleRange: f32 = 0.0;
    let mut i: u16 = 0;
    let mut particle: u32 = 0;
    let mut fade: f32 = 0.0;
    let mut grow: f32 = 0.0;
    let mut remaining: f32 = 0.0;
    let mut ratio: f32 = 0.0;
    let mut scale: f32 = 0.0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as u16) < (env.fix::<u16>(data + 80) as u16)) { 15 } else { 0 };
    }
    3 => {
    let __t1 = scale;
    env.set_fix::<f32>((env.fix::<u32>(data + 84) + ((i as u32) * 4)), __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = env.g::<f32>(2);
    scale = __t2;
    __pc = 3;
    }
    5 => {
    __pc = if ((scale as f64) < (env.g::<f32>(2) as f64)) { 4 } else { 3 };
    }
    6 => {
    scale = (env.x87_add(env.x87_mul((ratio as f64), (scaleRange as f64)), (env.fix::<f32>(this_ + 40) as f64)) as f32);
    __pc = 5;
    }
    7 => {
    ratio = (if ((grow as f64) > (fade as f64)) { fade } else { grow });
    __pc = 6;
    }
    8 => {
    let __t3 = (env.x87_div((remaining as f64), (env.fix::<f32>(this_ + 32) as f64)) as f32);
    grow = __t3;
    __pc = 7;
    }
    9 => {
    __pc = if ((((env.fix::<u16>(particle + 24) as u16) == (env.fix::<u16>(this_ + 36) as u16)) && ((remaining as f64) < (env.fix::<f32>(this_ + 32) as f64))) && ((env.fix::<f32>(this_ + 32) as f64) != (0.0f32 as f64))) { 8 } else { 7 };
    }
    10 => {
    remaining = (env.x87_sub((env.fix::<f32>(particle + 16) as f64), (env.fix::<f32>(particle + 12) as f64)) as f32);
    __pc = 9;
    }
    11 => {
    grow = 1.0f32;
    __pc = 10;
    }
    12 => {
    let __t4 = (env.x87_div((env.fix::<f32>(particle + 12) as f64), (env.fix::<f32>(this_ + 24) as f64)) as f32);
    fade = __t4;
    __pc = 11;
    }
    13 => {
    __pc = if ((((env.fix::<u16>(particle + 24) as u16) == (env.fix::<u16>(this_ + 28) as u16)) && ((env.fix::<f32>(particle + 12) as f64) < (env.fix::<f32>(this_ + 24) as f64))) && ((env.fix::<f32>(this_ + 24) as f64) != (0.0f32 as f64))) { 12 } else { 11 };
    }
    14 => {
    fade = 1.0f32;
    __pc = 13;
    }
    15 => {
    particle = (env.fix::<u32>(data + 112) + ((i as u32) * 28));
    __pc = 14;
    }
    16 => {
    i = (0 as u16);
    __pc = 2;
    }
    17 => {
    scaleRange = (env.x87_sub((1.0f32 as f64), (env.fix::<f32>(this_ + 40) as f64)) as f32);
    __pc = 16;
    }
    _ => { break; }
    }
    }
}
