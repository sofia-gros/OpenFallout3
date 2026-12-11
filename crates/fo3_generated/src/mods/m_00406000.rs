pub fn g00406000_m_FUN_00406000_0(env: &mut Env, this_: u32) -> u32 {
    let mut self_: u32 = 0;
    let mut form: u32 = 0;
    let mut obj: u32 = 0;
    let mut __pc: u32 = 8;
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
    return env.fix::<u32>(obj + 12);
    __pc = 1;
    }
    3 => {
    __pc = if (obj != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    return (env.fix::<i32>(form + 12) as u32);
    __pc = 3;
    }
    5 => {
    __pc = if (form != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    obj = (self_ as u32);
    __pc = 5;
    }
    7 => {
    form = (self_ as u32);
    __pc = 6;
    }
    8 => {
    self_ = (this_ as u32);
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return 0;
}
