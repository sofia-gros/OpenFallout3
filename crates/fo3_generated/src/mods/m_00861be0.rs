pub fn g00861be0_m_SelectLODRange_0(env: &mut Env, this_: u32, mut rank: i32) -> i32 {
    let mut threshold: f32 = 0.0;
    let mut selected: i32 = 0;
    let mut step: i32 = 0;
    let mut nearest: f32 = 0.0;
    let mut index: i32 = 0;
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return selected;
    __pc = 0;
    }
    2 => {
    step = ((step) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((step as i32) <= (rank as i32)) { 11 } else { 1 };
    }
    4 => {
    index = ((index) + 1);
    __pc = 5;
    }
    5 => {
    __pc = if ((index as i32) < ((env.fix::<u32>(this_ + 32) as i32) as i32)) { 9 } else { 2 };
    }
    6 => {
    let __t1 = env.fix::<f32>(((env.fix::<u32>(this_ + 36) as u32) + ((index as u32) * 16)) + 0);
    nearest = __t1;
    __pc = 4;
    }
    7 => {
    let __t2 = index;
    selected = __t2;
    __pc = 6;
    }
    8 => {
    let __t3 = env.fix::<f32>(((env.fix::<u32>(this_ + 36) as u32) + ((index as u32) * 16)) + 0);
    threshold = __t3;
    __pc = 7;
    }
    9 => {
    __pc = if (((env.fix::<f32>(((env.fix::<u32>(this_ + 36) as u32) + ((index as u32) * 16)) + 0) as f64) > (threshold as f64)) && ((env.fix::<f32>(((env.fix::<u32>(this_ + 36) as u32) + ((index as u32) * 16)) + 0) as f64) <= (nearest as f64))) { 8 } else { 4 };
    }
    10 => {
    index = 0;
    __pc = 5;
    }
    11 => {
    nearest = env.g::<f32>(5);
    __pc = 10;
    }
    12 => {
    step = 0;
    __pc = 3;
    }
    13 => {
    selected = (-1);
    __pc = 12;
    }
    14 => {
    threshold = env.g::<f32>(4);
    __pc = 13;
    }
    15 => {
    let __t4 = (if ((rank as i32) < ((((env.fix::<u32>(this_ + 32) as i32) as i32) - (1 as i32)) as i32)) { rank } else { (((env.fix::<u32>(this_ + 32) as i32) as i32) - (1 as i32)) });
    rank = __t4;
    __pc = 14;
    }
    16 => {
    let __t5 = 0;
    rank = __t5;
    __pc = 15;
    }
    17 => {
    __pc = if ((rank as i32) <= (0 as i32)) { 16 } else { 15 };
    }
    _ => { break; }
    }
    }
    return 0;
}
