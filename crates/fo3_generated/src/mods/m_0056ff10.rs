pub fn g0056ff10_m_FUN_0056ff10_0(env: &mut Env, this_: u32, object: u32) -> () {
    let mut previous: u32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((current != PTR_NULL) && (env.fix::<u32>(current + 8) != this_)) { 1 } else { 0 };
    }
    3 => {
    current = env.fix::<u32>(this_ + 28);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (object != PTR_NULL) { 4 } else { 3 };
    }
    6 => {
    let __t1 = object;
    env.set_fix::<u32>(this_ + 28, __t1);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if ((({ let __v = env.fix::<i32>(((previous + 4) as u32)) - 1; env.set_fix::<i32>(((previous + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 7 } else { 6 };
    }
    9 => {
    __pc = if (previous != PTR_NULL) { 8 } else { 6 };
    }
    10 => {
    __pc = if (previous != object) { 9 } else { 3 };
    }
    11 => {
    previous = env.fix::<u32>(this_ + 28);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}

pub fn g0056ff10_vdisp_1(env: &mut Env, obj: u32, a0: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}

pub fn g0056ff10_vdisp_2(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
