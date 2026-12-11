pub fn g005ae100_m_FUN_005ae100_0(env: &mut Env, this_: u32, index: u32) -> u32 {
    let mut i: u32 = 0;
    let mut cur: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    __pc = if (cur != PTR_NULL) { 8 } else { 1 };
    }
    3 => {
    i = ((i) + 1);
    __pc = 2;
    }
    4 => {
    let __t1 = env.fix::<u32>(cur + 4);
    cur = __t1;
    __pc = 3;
    }
    5 => {
    return env.fix::<u32>(cur + 0);
    __pc = 4;
    }
    6 => {
    __pc = if ((i as u32) == (index as u32)) { 5 } else { 4 };
    }
    7 => {
    return (0 as u32);
    __pc = 6;
    }
    8 => {
    __pc = if ((env.fix::<u32>(cur + 4) == 0) && (env.fix::<u32>(cur + 0) == 0)) { 7 } else { 6 };
    }
    9 => {
    cur = this_;
    __pc = 2;
    }
    10 => {
    i = (0 as u32);
    __pc = 9;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
