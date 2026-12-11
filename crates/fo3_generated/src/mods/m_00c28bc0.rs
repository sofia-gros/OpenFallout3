pub fn g00c28bc0_fn_0(env: &mut Env, fTime: f32, pMod: u32) -> () {
    let mut parts: u32 = 0;
    let mut usIndex: u16 = 0;
    let mut part: u32 = 0;
    let mut pos: u32 = 0;
    let mut dt: f32 = 0.0;
    let v: u32 = env.alloc(12);
    let mut __pc: u32 = 17;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t9 = usIndex;
    usIndex = ((__t9) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((usIndex as u16) < (env.fix::<u16>(pMod + 80) as u16)) { 14 } else { 0 };
    }
    3 => {
    let __t1 = fTime;
    env.set_fix::<f32>(part + 20, __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = (env.x87_add((env.fix::<f32>(pos + 8) as f64), (env.fix::<f32>(v + 8) as f64)) as f32);
    env.set_fix::<f32>(pos + 8, __t2);
    __pc = 3;
    }
    5 => {
    let __t3 = (env.x87_add((env.fix::<f32>(pos + 4) as f64), (env.fix::<f32>(v + 4) as f64)) as f32);
    env.set_fix::<f32>(pos + 4, __t3);
    __pc = 4;
    }
    6 => {
    let __t4 = (env.x87_add((env.fix::<f32>(pos + 0) as f64), (env.fix::<f32>(v + 0) as f64)) as f32);
    env.set_fix::<f32>(pos + 0, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = (env.x87_mul((env.fix::<f32>(part + 8) as f64), (dt as f64)) as f32);
    env.set_fix::<f32>(v + 8, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = (env.x87_mul((env.fix::<f32>(part + 4) as f64), (dt as f64)) as f32);
    env.set_fix::<f32>(v + 4, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = (env.x87_mul((env.fix::<f32>(part + 0) as f64), (dt as f64)) as f32);
    env.set_fix::<f32>(v + 0, __t7);
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    let __t8 = (env.x87_sub((dt as f64), (env.fix::<f32>(part + 20) as f64)) as f32);
    dt = __t8;
    __pc = 10;
    }
    12 => {
    dt = fTime;
    __pc = 11;
    }
    13 => {
    pos = env.ptr_add(env.fix::<u32>(pMod + 32), (((usIndex as i64)) * 12));
    __pc = 12;
    }
    14 => {
    part = env.ptr_add(parts, (((usIndex as i64)) * 28));
    __pc = 13;
    }
    15 => {
    usIndex = (0 as u16);
    __pc = 2;
    }
    16 => {
    parts = env.fix::<u32>(pMod + 112);
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    _ => { break; }
    }
    }
}

pub fn g00c28bc0_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
