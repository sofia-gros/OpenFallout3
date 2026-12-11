pub fn g00565970_m_FUN_00565970_0(env: &mut Env, this_: u32, node: u32) -> () {
    let mut tail: u32 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = node;
    env.set_fix::<u32>(tail + 4, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if (env.fix::<u32>(tail + 4) != PTR_NULL) { 3 } else { 1 };
    }
    3 => {
    let __t2 = env.fix::<u32>(tail + 4);
    tail = __t2;
    __pc = 2;
    }
    4 => {
    return;
    __pc = 2;
    }
    5 => {
    let __t3 = node;
    env.set_fix::<u32>(this_ + 0, __t3);
    __pc = 4;
    }
    6 => {
    __pc = if (!(tail != PTR_NULL)) { 5 } else { 2 };
    }
    7 => {
    tail = env.fix::<u32>(this_ + 0);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
