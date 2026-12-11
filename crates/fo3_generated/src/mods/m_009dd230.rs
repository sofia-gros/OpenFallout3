pub fn g009dd230_m_FUN_009dd230_0(env: &mut Env, this_: u32, a: u32, b: bool) -> () {
    let mut p: u32 = 0;
    let mut f: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0.0f32;
    env.set_fix::<f32>(f + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0.0f32;
    env.set_fix::<f32>(f + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0.0f32;
    env.set_fix::<f32>(f + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = 0.0f32;
    env.set_fix::<f32>(f + 0, __t4);
    __pc = 3;
    }
    5 => {
    __pc = if (f != PTR_NULL) { 4 } else { 0 };
    }
    6 => {
    f = env.fix::<u32>(p + 28);
    __pc = 5;
    }
    7 => {
    __pc = if (p != PTR_NULL) { 6 } else { 0 };
    }
    8 => {
    p = env.fix::<u32>(a + 40);
    __pc = 7;
    }
    9 => {
    __pc = if (a != PTR_NULL) { 8 } else { 0 };
    }
    10 => {
    let __t5 = (!b);
    env.set_fix::<bool>(this_ + 178, __t5);
    __pc = 9;
    }
    11 => {
    let __t6 = b;
    env.set_fix::<bool>(this_ + 162, __t6);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
