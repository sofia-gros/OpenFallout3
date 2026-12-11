pub fn g00639960_m_FUN_00639960_0(env: &mut Env, this_: u32, key: i32, unused: i32) -> bool {
    let mut handled: bool = false;
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return handled;
    __pc = 0;
    }
    2 => {
    let __t1 = true;
    handled = __t1;
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    __pc = if (((((key as i32) == (11 as i32)) && ((env.fix::<i32>(this_ + 108) as i32) != (4 as i32))) && ((env.fix::<i32>(this_ + 108) as i32) != (3 as i32))) && ((env.fix::<i32>(this_ + 36) as i32) == (1 as i32))) { 3 } else { 1 };
    }
    5 => {
    handled = false;
    __pc = 4;
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00639960_vdisp_1(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
