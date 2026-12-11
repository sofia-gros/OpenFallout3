pub fn g00beaf40_m_FloatAction_1(env: &mut Env, this_: u32) -> () {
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

pub fn g00beaf40_m_FUN_00beaf40_0(env: &mut Env, this_: u32, type_: i32, val: f32) -> () {
    let mut cur: u32 = 0;
    let mut act: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (act as u32);
    env.set_fix::<u32>(cur + 8, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(cur + 8) != PTR_NULL) { 3 } else { 1 };
    }
    3 => {
    let __t2 = env.fix::<u32>(cur + 8);
    cur = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = (act as u32);
    env.set_fix::<u32>(this_ + 16, __t3);
    __pc = 0;
    }
    5 => {
    __pc = if (cur != PTR_NULL) { 2 } else { 4 };
    }
    6 => {
    let __t4 = type_;
    env.set_fix::<i32>(act + 4, __t4);
    __pc = 5;
    }
    7 => {
    let __t5 = val;
    env.set_fix::<f32>(act + 12, __t5);
    __pc = 6;
    }
    8 => {
    let __t6: u32 = env.alloc(16);
    g00beaf40_m_FloatAction_1(env, __t6);
    act = __t6;
    __pc = 7;
    }
    9 => {
    cur = env.fix::<u32>(this_ + 16);
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
