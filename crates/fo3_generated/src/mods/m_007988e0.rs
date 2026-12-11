pub fn g007988e0_m_FUN_007988e0_0(env: &mut Env, this_: u32, next: u32) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (next != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    let __t1 = next;
    env.set_fix::<u32>(this_ + 132, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (env.fix::<u32>(this_ + 132) != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = if (env.fix::<u32>(this_ + 132) != PTR_NULL) { 6 } else { 3 };
    }
    _ => { break; }
    }
    }
}

pub fn g007988e0_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g007988e0_vdisp_2(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g007988e0_vdisp_3(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
