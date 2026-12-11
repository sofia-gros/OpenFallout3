pub fn g00aac080_m_FUN_00aac080_0(env: &mut Env, this_: u32) -> f32 {
    let mut area: f32 = 0.0;
    let mut i: i32 = 0;
    let mut n: i32 = 0;
    let mut j: i32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((area as f64) * (0.5f64 as f64)) as f32);
    __pc = 0;
    }
    2 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 36) as i32)) { 7 } else { 1 };
    }
    4 => {
    let __t1 = (env.x87_sub((area as f64), env.x87_mul((env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((i as u32) * 12)) + 4) as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((j as u32) * 12)) + 0) as f64))) as f32);
    area = __t1;
    __pc = 2;
    }
    5 => {
    let __t2 = (env.x87_add((area as f64), env.x87_mul((env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((i as u32) * 12)) + 0) as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((j as u32) * 12)) + 4) as f64))) as f32);
    area = __t2;
    __pc = 4;
    }
    6 => {
    j = ((((i as i32) + (1 as i32)) as i32) % (n as i32));
    __pc = 5;
    }
    7 => {
    n = env.fix::<i32>(this_ + 36);
    __pc = 6;
    }
    8 => {
    i = 0;
    __pc = 3;
    }
    9 => {
    area = 0.0f32;
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
