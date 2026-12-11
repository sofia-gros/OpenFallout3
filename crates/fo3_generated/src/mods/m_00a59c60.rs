pub fn g00a59c60_m_FUN_00a59c60_0(env: &mut Env, this_: u32, aiValue: i32) -> () {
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
    __pc = if (env.fix::<u32>(this_ + 24) != 0) { 1 } else { 0 };
    }
    3 => {
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00a59c60_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g00a59c60_vdisp_2(env: &mut Env, obj: u32, a0: i32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
