pub fn g00957c00_m_Set_1(env: &mut Env, this_: u32, o: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<f32>(o + 12);
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = env.fix::<f32>(o + 8);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = env.fix::<f32>(o + 4);
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = env.fix::<f32>(o + 0);
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00957c00_fn_0(env: &mut Env, p: u32, out: u32) -> () {
    let mut n: i32 = 0;
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = i;
    i = ((__t1) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (n as i32)) { 4 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if env.fix::<bool>(env.fix::<u32>(env.fix::<u32>(p + 12) + ((i as u32) * 4)) + 4) { 3 } else { 1 };
    }
    5 => {
    i = 0;
    __pc = 2;
    }
    6 => {
    n = env.fix::<i32>(p + 16);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
