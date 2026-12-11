pub fn g0054d4a0_m_FUN_0054d4a0_0(env: &mut Env, this_: u32, index: u32, value: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = value;
    env.set_fix::<i32>(((this_ + 68) + ((index as u32) * 4)), __t1);
    __pc = 1;
    }
    3 => {
    __pc = if ((((((value as i32) - (32 as i32)) as u32) as u32) <= (13 as u32)) || ((value as i32) == ((-1) as i32))) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g0054d4a0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
