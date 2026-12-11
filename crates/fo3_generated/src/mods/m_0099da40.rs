pub fn g0099da40_m_Set_1(env: &mut Env, this_: u32, a: f32, b: f32, c: f32, d: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<f32>(d));
    env.set_fix::<f32>(this_ + 204, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = c;
    env.set_fix::<f32>(this_ + 200, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = b;
    env.set_fix::<f32>(this_ + 196, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = a;
    env.set_fix::<f32>(this_ + 192, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g0099da40_m_FUN_0099da40_0(env: &mut Env, this_: u32, matrix: u32) -> () {
    let mut second: f32 = 0.0;
    let mut third: f32 = 0.0;
    let mut fourth: f32 = 0.0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    fourth = env.fix::<f32>(this_ + 204);
    __pc = 1;
    }
    3 => {
    third = (env.x87_div((1.0f32 as f64), (env.fix::<f32>((matrix + 0) + ((10 as u32) * 4)) as f64)) as f32);
    __pc = 2;
    }
    4 => {
    second = (env.x87_div((1.0f32 as f64), (env.fix::<f32>((matrix + 0) + ((5 as u32) * 4)) as f64)) as f32);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
