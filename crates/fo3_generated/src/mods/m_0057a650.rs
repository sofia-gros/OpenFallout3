pub fn g0057a650_m_FUN_0057a650_0(env: &mut Env, this_: u32, delay: u32) -> bool {
    let mut now: u32 = 0;
    let mut deadline: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return false;
    __pc = 0;
    }
    2 => {
    return true;
    __pc = 1;
    }
    3 => {
    let __t1 = ((now as u32) + (delay as u32));
    env.set_fix::<u32>(this_ + 24, __t1);
    __pc = 2;
    }
    4 => {
    __pc = if ((now as u32) > (deadline as u32)) { 3 } else { 1 };
    }
    5 => {
    let __t2 = 2147483648;
    deadline = __t2;
    __pc = 4;
    }
    6 => {
    __pc = if ((deadline as u32) > (2147483648 as u32)) { 5 } else { 4 };
    }
    7 => {
    deadline = env.fix::<u32>(this_ + 24);
    __pc = 6;
    }
    8 => {
    now = g0057a650_disp_1(env, env.gptr(93));
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0057a650_disp_1(env: &mut Env, tok: u32) -> u32 {
    match tok {

        _ => 0,
    }
}
