pub fn g00a435e0_m_FUN_00a435e0_0(env: &mut Env, this_: u32, arg: i32) -> bool {
    let mut __pc: u32 = 3;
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
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i32>(this_ + 32) as i32) != (0 as i32)) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return false;
}

pub fn g00a435e0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
