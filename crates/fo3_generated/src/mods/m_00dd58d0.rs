pub fn g00dd58d0_m_FUN_00dd58d0_0(env: &mut Env, this_: u32, unused: i32, k: i32, l: u32, count: i32, outMin: u32, outMax: u32) -> () {
    let mut mn: f32 = 0.0;
    let mut mx: f32 = 0.0;
    let mut p: u32 = 0;
    let mut i: i32 = 0;
    let mut a0: f32 = 0.0;
    let mut a1: f32 = 0.0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = mx;
    env.set_fix::<f32>(outMax, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = mn;
    env.set_fix::<f32>(outMin, __t2);
    __pc = 1;
    }
    3 => {
    let __t5 = i;
    i = ((__t5) + 1);
    __pc = 4;
    }
    4 => {
    __pc = if ((i as i32) < (count as i32)) { 10 } else { 2 };
    }
    5 => {
    let __t3 = a1;
    mx = __t3;
    __pc = 3;
    }
    6 => {
    __pc = if (!((mx as f64) > (a1 as f64))) { 5 } else { 3 };
    }
    7 => {
    let __t4 = a0;
    mn = __t4;
    __pc = 6;
    }
    8 => {
    __pc = if (!((mn as f64) < (a0 as f64))) { 7 } else { 6 };
    }
    9 => {
    a1 = env.fix::<f32>((((env.fix::<u32>((this_ + 8) + 0) + ((env.fix::<i32>((p + ((i as u32) * 20)) + 0) as u32) * 108)) + 4) + ((k as u32) * 8)) + 4);
    __pc = 8;
    }
    10 => {
    a0 = env.fix::<f32>((((env.fix::<u32>((this_ + 8) + 0) + ((env.fix::<i32>((p + ((i as u32) * 20)) + 0) as u32) * 108)) + 4) + ((k as u32) * 8)) + 0);
    __pc = 9;
    }
    11 => {
    i = 1;
    __pc = 4;
    }
    12 => {
    p = (l + 4);
    __pc = 11;
    }
    13 => {
    mx = env.fix::<f32>((((env.fix::<u32>((this_ + 8) + 0) + ((env.fix::<i32>(((l + 4) + ((0 as u32) * 20)) + 0) as u32) * 108)) + 4) + ((k as u32) * 8)) + 4);
    __pc = 12;
    }
    14 => {
    mn = env.fix::<f32>((((env.fix::<u32>((this_ + 8) + 0) + ((env.fix::<i32>(((l + 4) + ((0 as u32) * 20)) + 0) as u32) * 108)) + 4) + ((k as u32) * 8)) + 0);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
