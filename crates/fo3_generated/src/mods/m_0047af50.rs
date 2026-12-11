pub fn g0047af50_m_FUN_0047af50_0(env: &mut Env, this_: u32, param2: i32, param3: i32) -> bool {
    let mut deltaX: i32 = 0;
    let mut deltaY: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    return false;
    __pc = 1;
    }
    3 => {
    __pc = if (((deltaX as i32) == (0 as i32)) && ((deltaY as i32) == (0 as i32))) { 2 } else { 1 };
    }
    4 => {
    __pc = 3;
    }
    5 => {
    deltaY = ((param3 as i32) - (env.fix::<i32>(this_ + 8) as i32));
    __pc = 4;
    }
    6 => {
    deltaX = ((param2 as i32) - (env.fix::<i32>(this_ + 4) as i32));
    __pc = 5;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g0047af50_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
