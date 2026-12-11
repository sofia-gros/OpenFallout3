pub fn g00c46230_m_FUN_00c46230_0(env: &mut Env, this_: u32) -> () {
    let mut tmp: u32 = 0;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u32>(this_ + 0);
    tmp = __t1;
    __pc = 1;
    }
    3 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 2 } else { 0 };
    }
    4 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 0, __t2);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    _ => { break; }
    }
    }
}
