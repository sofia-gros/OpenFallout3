pub fn g00c46270_m_AssignRefCounted_0(env: &mut Env, this_: u32, other: u32) -> u32 {
    let mut object: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return this_;
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    object = env.fix::<u32>(this_ + 0);
    __pc = 2;
    }
    4 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 3 } else { 1 };
    }
    5 => {
    let __t1 = env.fix::<u32>(other + 0);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = if ((({ let __v = env.fix::<i32>(((object + 4) as u32)) - 1; env.set_fix::<i32>(((object + 4) as u32), __v); __v }) as i32) == (0 as i32)) { 6 } else { 5 };
    }
    8 => {
    object = env.fix::<u32>(this_ + 0);
    __pc = 7;
    }
    9 => {
    __pc = if (env.fix::<u32>(this_ + 0) != PTR_NULL) { 8 } else { 5 };
    }
    10 => {
    __pc = if (env.fix::<u32>(this_ + 0) != env.fix::<u32>(other + 0)) { 9 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}

pub fn g00c46270_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
