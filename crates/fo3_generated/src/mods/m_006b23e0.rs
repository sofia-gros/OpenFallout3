pub fn g006b23e0_m_FUN_006b23e0_0(env: &mut Env, this_: u32, replacement: u32) -> () {
    let mut old: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (replacement != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t1 = replacement;
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if (!(({ let __v = env.fix::<i32>(((old + 4) as u32)) - 1; env.set_fix::<i32>(((old + 4) as u32), __v); __v }) != 0)) { 5 } else { 4 };
    }
    7 => {
    __pc = if (old != PTR_NULL) { 6 } else { 4 };
    }
    8 => {
    __pc = if (old != replacement) { 7 } else { 1 };
    }
    9 => {
    old = env.fix::<u32>(this_ + 0);
    __pc = 8;
    }
    10 => {
    __pc = if (env.fix::<i32>(this_ + 4) != 0) { 9 } else { 0 };
    }
    _ => { break; }
    }
    }
}

pub fn g006b23e0_vdisp_1(env: &mut Env, obj: u32, a0: u32, a1: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g006b23e0_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
