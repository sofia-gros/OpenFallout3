pub fn g00c92a80_m_S00c92a80_Range_2(env: &mut Env, this_: u32, b: f32, a: f32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (if ((env.fix::<f32>(this_ + 8) as f64) == (0.0f32 as f64)) { 0.0f32 } else { (env.x87_div((1.0f32 as f64), (env.fix::<f32>(this_ + 8) as f64)) as f32) });
    env.set_fix::<f32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_sub((b as f64), (a as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = b;
    env.set_fix::<f32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = a;
    env.set_fix::<f32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00c92a80_m_FUN_00c92a80_0(env: &mut Env, this_: u32, a0: i32, a1: i32) -> () {
    let mut b: f32 = 0.0;
    let mut a: f32 = 0.0;
    let r: u32 = env.alloc(16);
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
    g00c92a80_m_S00c92a80_Range_2(env, r, b, a);
    __pc = 1;
    }
    3 => {
    a = env.fix::<f32>((env.ptr_add((env.fix::<u32>(this_ + 8) as u32), (24 as i64)) as u32));
    __pc = 2;
    }
    4 => {
    b = env.fix::<f32>((env.ptr_add((env.fix::<u32>(this_ + 8) as u32), (24 as i64)) as u32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00c92a80_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32, a2: u32, a3: u32, a4: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
