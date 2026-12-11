pub fn g00c4d9d0_m_FUN_00c4d9d0_0(env: &mut Env, this_: u32) -> f32 {
    let mut i: i32 = 0;
    let mut area8: f32 = 0.0;
    let mut j3: i32 = 0;
    let mut a9: u32 = 0;
    let mut b: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (((area8 as f64) * (0.5f64 as f64)) as f32);
    __pc = 0;
    }
    2 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (env.fix::<i32>(this_ + 36) as i32)) { 8 } else { 1 };
    }
    4 => {
    let __t1 = (((area8 as f64) - ((((env.fix::<f32>(b + 4) as f64) as f64) * (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((j3 as u32) * 12)) + 0) as f64)) as f64)) as f32);
    area8 = __t1;
    __pc = 2;
    }
    5 => {
    b = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((i as u32) * 12));
    __pc = 4;
    }
    6 => {
    let __t2 = (env.x87_add((area8 as f64), env.x87_mul((env.fix::<f32>(a9 + 0) as f64), (env.fix::<f32>((env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((j3 as u32) * 12)) + 4) as f64))) as f32);
    area8 = __t2;
    __pc = 5;
    }
    7 => {
    a9 = (env.fix::<u32>(env.fix::<u32>(this_ + 0) + 4) + ((i as u32) * 12));
    __pc = 6;
    }
    8 => {
    j3 = ((((i as i32) + (1 as i32)) as i32) % (env.fix::<i32>(this_ + 36) as i32));
    __pc = 7;
    }
    9 => {
    let __t4 = 0;
    i = __t4;
    __pc = 3;
    }
    10 => {
    area8 = 0.0f32;
    __pc = 9;
    }
    11 => {
    __pc = 10;
    }
    _ => { break; }
    }
    }
    return 0.0;
}
