pub fn g00a56910_m_add3clobberW_1(env: &mut Env, this_: u32, other: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.x87_add((env.fix::<f32>(this_ + 8) as f64), (env.fix::<f32>(other + 8) as f64)) as f32);
    env.set_fix::<f32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.x87_add((env.fix::<f32>(other + 4) as f64), (env.fix::<f32>(this_ + 4) as f64)) as f32);
    env.set_fix::<f32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.x87_add((env.fix::<f32>(this_ + 0) as f64), (env.fix::<f32>(other + 0) as f64)) as f32);
    env.set_fix::<f32>(this_ + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00a56910_m_FUN_00a56910_0(env: &mut Env, this_: u32, ids: u32, numIds: i32, verticesOut: u32) -> () {
    let mut base: u32 = 0;
    let mut i: i32 = 0;
    let mut ptr: u32 = 0;
    let mut vertex: u32 = 0;
    let mut __pc: u32 = 8;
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
    __pc = if ((i as i32) < (numIds as i32)) { 5 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    vertex = ptr;
    __pc = 3;
    }
    5 => {
    ptr = (base + ((i as u32) * 16));
    __pc = 4;
    }
    6 => {
    i = 0;
    __pc = 2;
    }
    7 => {
    base = (verticesOut as u32);
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00a56910_vdisp_2(env: &mut Env, obj: u32, a0: u32, a1: i32, a2: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
