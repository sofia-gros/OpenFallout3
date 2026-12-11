pub fn g0043b950_m_Registry_2(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 0;
    loop {
    match __pc {
    0 => {
    break;
    }
    _ => { break; }
    }
    }
}

pub fn g0043b950_m_ListenerBase_3(env: &mut Env, this_: u32, a: i32, b: f32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = b;
    env.set_fix::<f32>(this_ + 4, __t1);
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

pub fn g0043b950_m_FUN_0043b950_0(env: &mut Env, this_: u32, a: i32, b: f32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1: u32 = env.alloc(276);
    g0043b950_m_Registry_2(env, __t1);
    let __t2 = __t1;
    env.set_gptr(24, __t2);
    __pc = 1;
    }
    3 => {
    g0043b950_m_ListenerBase_3(env, this_, a, b);
    __pc = if (!(env.gptr(24) != PTR_NULL)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}

pub fn g0043b950_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
