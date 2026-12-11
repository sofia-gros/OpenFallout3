pub fn g00571cd0_m_FUN_00571cd0_0(env: &mut Env, this_: u32, param2: i32, param3: i32) -> f32 {
    let mut limitBase: u32 = 0;
    let mut index: u32 = 0;
    let mut limit: u32 = 0;
    let mut result: f32 = 0.0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return result;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<f32>(env.fix::<u32>(this_ + 32) + ((index as u32) * 4));
    result = __t1;
    __pc = 1;
    }
    3 => {
    let __t2 = env.g::<f32>(37);
    result = __t2;
    __pc = 1;
    }
    4 => {
    __pc = if ((index as u32) < (limit as u32)) { 2 } else { 3 };
    }
    5 => {
    __pc = 4;
    }
    6 => {
    limit = ((limitBase as u32) * (limitBase as u32));
    __pc = 5;
    }
    7 => {
    index = ((((limitBase as u32) * ((param3 as u32) as u32)) as u32) + ((param2 as u32) as u32));
    __pc = 6;
    }
    8 => {
    limitBase = (env.fix::<i32>(this_ + 40) as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
