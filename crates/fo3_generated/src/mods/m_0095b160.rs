pub fn g0095b160_m_FUN_009a1a00_1(env: &mut Env, this_: u32, a: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 1;
    env.set_fix::<u32>(this_ + 4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g0095b160_m_FUN_0095b160_0(env: &mut Env, this_: u32, data: u32) -> () {
    let mut input: u32 = 0;
    let mut defaultStrength: f64 = 0.0;
    let mut bridge: u32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    env.set_fix::<u16>(current + 6, ((env.fix::<u16>(current + 6)) + 1));
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u16>(current + 4) != 0) { 2 } else { 1 };
    }
    4 => {
    current = env.fix::<u32>(this_ + 12);
    __pc = 3;
    }
    5 => {
    let __t1 = (defaultStrength as f32);
    env.set_fix::<f32>(this_ + 28, __t1);
    __pc = 4;
    }
    6 => {
    let __t2 = (1 as u16);
    env.set_fix::<u16>(bridge + 0, __t2);
    __pc = 5;
    }
    7 => {
    bridge = (this_ + 16);
    __pc = 6;
    }
    8 => {
    let __t3 = env.obj_base(105, 0);
    env.set_fix::<u32>(this_ + 0, __t3);
    __pc = 7;
    }
    9 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 8, __t4);
    __pc = 8;
    }
    10 => {
    let __t5 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t5);
    __pc = 9;
    }
    11 => {
    let __t6 = input;
    env.set_fix::<u32>(this_ + 12, __t6);
    __pc = 10;
    }
    12 => {
    defaultStrength = (env.g::<f32>(82) as f64);
    __pc = 11;
    }
    13 => {
    input = data;
    __pc = 12;
    }
    _ => { break; }
    }
    }
}
