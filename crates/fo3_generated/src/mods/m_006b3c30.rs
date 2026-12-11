pub fn g006b3c30_m_FUN_006b3c30_0(env: &mut Env, this_: u32, expected: i32) -> bool {
    let mut changed: bool = false;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return changed;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = true;
    changed = __t1;
    __pc = 2;
    }
    4 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 140, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if ((expected as i32) == (env.fix::<i32>(this_ + 140) as i32)) { 4 } else { 1 };
    }
    6 => {
    changed = false;
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g006b3c30_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
