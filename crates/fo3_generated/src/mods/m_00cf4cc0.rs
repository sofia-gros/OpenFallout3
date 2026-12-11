pub fn g00cf4cc0_m_Dispatch114Fields_3(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 268, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 264, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u8);
    env.set_fix::<u8>(this_ + 0, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 260, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}

pub fn g00cf4cc0_m_Guard43_4(env: &mut Env, this_: u32, a: i32, b: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = b;
    env.set_fix::<i32>(this_ + 0, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<i32>(this_ + 4, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00cf4cc0_m_FUN_0043b7f0_1(env: &mut Env, this_: u32, a: i32, b: i32) -> () {
    let mut p: u32 = 0;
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
    p = (env.gptr(589) as u32);
    __pc = 1;
    }
    3 => {
    let __t1: u32 = env.alloc(276);
    g00cf4cc0_m_Dispatch114Fields_3(env, __t1);
    let __t2 = (__t1 as u32);
    env.set_gptr(589, __t2);
    __pc = 2;
    }
    4 => {
    g00cf4cc0_m_Guard43_4(env, this_, a, b);
    __pc = if (!(env.gptr(589) != PTR_NULL)) { 3 } else { 2 };
    }
    _ => { break; }
    }
    }
}

pub fn g00cf4cc0_fn_0(env: &mut Env) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
}

pub fn g00cf4cc0_vdisp_2(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
