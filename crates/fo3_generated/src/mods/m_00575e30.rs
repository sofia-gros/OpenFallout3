pub fn g00575e30_m_FUN_00575e30_0(env: &mut Env, this_: u32, p: u32) -> () {
    let mut old: u32 = 0;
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
    __pc = if (p != PTR_NULL) { 1 } else { 0 };
    }
    3 => {
    let __t1 = (p as u32);
    env.set_fix::<u32>(this_ + 52, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((old != PTR_NULL) && ((({ let __v = env.fix::<i32>(((old + 4) as u32)) - 1; env.set_fix::<i32>(((old + 4) as u32), __v); __v }) as i32) == (0 as i32))) { 4 } else { 3 };
    }
    6 => {
    __pc = if (old != p) { 5 } else { 0 };
    }
    7 => {
    old = (env.fix::<u32>(this_ + 52) as u32);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}

pub fn g00575e30_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
