pub fn g005167e0_m_FUN_005167e0_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut q: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (p != PTR_NULL) { 6 } else { 0 };
    }
    2 => {
    let __t1 = 0;
    env.set_fix::<i32>(q + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = env.fix::<u32>(p + 4);
    p = __t2;
    __pc = 2;
    }
    4 => {
    __pc = 0;
    }
    5 => {
    __pc = if (!(q != PTR_NULL)) { 4 } else { 3 };
    }
    6 => {
    q = env.fix::<u32>(p + 0);
    __pc = 5;
    }
    7 => {
    __pc = if (p != PTR_NULL) { 6 } else { 0 };
    }
    8 => {
    p = env.fix::<u32>(this_ + 8);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
