pub fn g007b8fc0_m_factor_1(env: &mut Env, this_: u32) -> f32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (if ((((((env.fix::<u32>(this_ + 96) as u32) >> ((17) as u32)) as u8) as i32) & (1 as i32)) != 0) { 1.0f32 } else { env.fix::<f32>(this_ + 100) });
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0.0;
}

pub fn g007b8fc0_fn_0(env: &mut Env, settings: u32, first: u32, second: u32, modifier: u8, mut amount: f32) -> f32 {
    let delta: u32 = env.alloc(12);
    let mut speed: f32 = 0.0;
    let mut planar: f32 = 0.0;
    let mut angle: f32 = 0.0;
    let mut distance: f32 = 0.0;
    let mut __pc: u32 = 15;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((planar as f64) / (((((angle as f64)).cos() as f64) * (speed as f64)) as f64)) as f32);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    planar = ((env.x87_add(env.x87_mul((env.fix::<f32>(delta + 0) as f64), (env.fix::<f32>(delta + 0) as f64)), env.x87_mul((env.fix::<f32>(delta + 4) as f64), (env.fix::<f32>(delta + 4) as f64)))).sqrt() as f32);
    __pc = 2;
    }
    4 => {
    let __t1 = (env.x87_mul((amount as f64), (env.g::<f32>(179) as f64)) as f32);
    amount = __t1;
    __pc = 3;
    }
    5 => {
    __pc = if ((modifier != 0) && ((amount as f64) == (0.0f32 as f64))) { 4 } else { 3 };
    }
    6 => {
    return (env.x87_div((distance as f64), (amount as f64)) as f32);
    __pc = 0;
    }
    7 => {
    distance = ((env.x87_add(env.x87_add(env.x87_mul((env.fix::<f32>(delta + 0) as f64), (env.fix::<f32>(delta + 0) as f64)), env.x87_mul((env.fix::<f32>(delta + 4) as f64), (env.fix::<f32>(delta + 4) as f64))), env.x87_mul((env.fix::<f32>(delta + 8) as f64), (env.fix::<f32>(delta + 8) as f64)))).sqrt() as f32);
    __pc = 6;
    }
    8 => {
    __pc = if ((g007b8fc0_m_factor_1(env, settings) as f64) != (0.0f32 as f64)) { 5 } else { 7 };
    }
    9 => {
    let __t2 = env.fix::<f32>(settings + 104);
    speed = __t2;
    __pc = 8;
    }
    10 => {
    __pc = if ((amount as f64) == (0.0f32 as f64)) { 9 } else { 8 };
    }
    11 => {
    speed = amount;
    __pc = 10;
    }
    12 => {
    let __t3 = (env.x87_sub((env.fix::<f32>(first + 8) as f64), (env.fix::<f32>(second + 8) as f64)) as f32);
    env.set_fix::<f32>(delta + 8, __t3);
    __pc = 11;
    }
    13 => {
    let __t4 = (env.x87_sub((env.fix::<f32>(first + 4) as f64), (env.fix::<f32>(second + 4) as f64)) as f32);
    env.set_fix::<f32>(delta + 4, __t4);
    __pc = 12;
    }
    14 => {
    let __t5 = (env.x87_sub((env.fix::<f32>(first + 0) as f64), (env.fix::<f32>(second + 0) as f64)) as f32);
    env.set_fix::<f32>(delta + 0, __t5);
    __pc = 13;
    }
    15 => {
    __pc = 14;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
