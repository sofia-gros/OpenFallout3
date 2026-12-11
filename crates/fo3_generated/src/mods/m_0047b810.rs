pub fn g0047b810_m_FUN_0047b810_0(env: &mut Env, this_: u32, value: u32) -> () {
    let mut old: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 56, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if (value != PTR_NULL) { 2 } else { 1 };
    }
    4 => {
    let __t2 = value;
    env.set_fix::<u32>(this_ + 96, __t2);
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = if ((old != PTR_NULL) && ((({ let __v = env.fix::<i32>(((old + 4) as u32)) - 1; env.set_fix::<i32>(((old + 4) as u32), __v); __v }) as i32) == (0 as i32))) { 5 } else { 4 };
    }
    7 => {
    __pc = if (old != value) { 6 } else { 1 };
    }
    8 => {
    old = env.fix::<u32>(this_ + 96);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g0047b810_vdisp_1(env: &mut Env, obj: u32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
