pub fn g0054ae40_m_FUN_0054ae40_0(env: &mut Env, this_: u32, form: u32) -> () {
    let mut target: u32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (target != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    target = env.fix::<u32>(form + 96);
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<i32>(form + 28) as i32) == (env.fix::<i32>(this_ + 8) as i32)) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g0054ae40_vdisp_1(env: &mut Env, obj: u32, a0: bool) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
