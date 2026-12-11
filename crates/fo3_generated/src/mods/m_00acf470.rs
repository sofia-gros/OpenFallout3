pub fn g00acf470_m_UpdateAges_0(env: &mut Env, this_: u32, time: f32, particles: u32) -> () {
    let mut info: u16 = 0;
    let mut index: u16 = 0;
    let mut age: u32 = 0;
    let mut r: f32 = 0.0;
    let mut __pc: u32 = 21;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((info as i32) > (0 as i32)) { 10 } else { 0 };
    }
    2 => {
    info = ((info) - 1);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<f32>(age + 16) as f64) < (r as f64)) { 4 } else { 2 };
    }
    6 => {
    let __t1 = r;
    env.set_fix::<f32>(age + 12, __t1);
    __pc = 5;
    }
    7 => {
    let __t2 = (env.x87_add(env.x87_sub((time as f64), (env.fix::<f32>(age + 20) as f64)), (env.fix::<f32>(age + 12) as f64)) as f32);
    r = __t2;
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    age = (env.fix::<u32>(particles + 112) + ((index as u32) * 28));
    __pc = 8;
    }
    10 => {
    index = (((info as i32) - (1 as i32)) as u16);
    __pc = 9;
    }
    11 => {
    info = env.fix::<u16>(particles + 80);
    __pc = 1;
    }
    12 => {
    __pc = if ((info as i32) > (0 as i32)) { 19 } else { 0 };
    }
    13 => {
    info = ((info) - 1);
    __pc = 12;
    }
    14 => {
    __pc = 13;
    }
    15 => {
    __pc = if ((r as f64) > (env.fix::<f32>(age + 16) as f64)) { 14 } else { 13 };
    }
    16 => {
    let __t3 = r;
    env.set_fix::<f32>(age + 12, __t3);
    __pc = 15;
    }
    17 => {
    r = (env.x87_add(env.x87_sub((time as f64), (env.fix::<f32>(age + 20) as f64)), (env.fix::<f32>(age + 12) as f64)) as f32);
    __pc = 16;
    }
    18 => {
    age = (env.fix::<u32>(particles + 112) + ((index as u32) * 28));
    __pc = 17;
    }
    19 => {
    index = (((info as i32) - (1 as i32)) as u16);
    __pc = 18;
    }
    20 => {
    info = env.fix::<u16>(particles + 80);
    __pc = 12;
    }
    21 => {
    __pc = if (env.fix::<bool>(this_ + 24) && (env.fix::<u32>(this_ + 28) != PTR_NULL)) { 11 } else { 20 };
    }
    _ => { break; }
    }
    }
}

pub fn g00acf470_vdisp_1(env: &mut Env, obj: u32, a0: u16) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00acf470_vdisp_2(env: &mut Env, obj: u32, a0: f32, a1: f32, a2: u16, a3: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
