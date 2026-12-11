pub fn g00a4e1b0_m_FUN_00a4e1b0_0(env: &mut Env, this_: u32, index: i32) -> () {
    let mut entry: u32 = 0;
    let mut last: i32 = 0;
    let mut swapped: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = swapped;
    env.set_fix::<u32>((env.fix::<u32>(this_ + 68) + ((index as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    swapped = env.fix::<u32>(env.fix::<u32>(this_ + 68) + ((last as u32) * 4));
    __pc = 1;
    }
    3 => {
    env.set_fix::<i32>(this_ + 72, ((env.fix::<i32>(this_ + 72)) - 1));
    last = ((env.fix::<i32>(this_ + 72)) - 1);
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if ((env.fix::<i16>(entry + 6) as i32) == (0 as i32)) { 4 } else { 3 };
    }
    6 => {
    let __t2 = (((env.fix::<i16>(entry + 6) as i32) - (1 as i32)) as i16);
    env.set_fix::<i16>(entry + 6, __t2);
    __pc = 5;
    }
    7 => {
    __pc = if ((env.fix::<u16>(entry + 4) as i32) != (0 as i32)) { 6 } else { 3 };
    }
    8 => {
    entry = env.fix::<u32>(env.fix::<u32>(this_ + 68) + ((index as u32) * 4));
    __pc = 7;
    }
    _ => { break; }
    }
    }
}

pub fn g00a4e1b0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
