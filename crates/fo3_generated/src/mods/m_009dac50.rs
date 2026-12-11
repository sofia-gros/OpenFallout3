pub fn g009dac50_m_FUN_009dac50_0(env: &mut Env, this_: u32, p: u32) -> () {
    let mut old: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = p;
    env.set_fix::<u32>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    __pc = if ((env.fix::<i16>(old + 6) as i32) == (0 as i32)) { 2 } else { 1 };
    }
    4 => {
    let __t2 = (((env.fix::<i16>(old + 6) as i32) - (1 as i32)) as i16);
    env.set_fix::<i16>(old + 6, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if ((old != 0) && ((env.fix::<i16>(old + 4) as i32) != (0 as i32))) { 4 } else { 1 };
    }
    6 => {
    old = env.fix::<u32>(this_ + 24);
    __pc = 5;
    }
    7 => {
    let __t3 = (((env.fix::<i16>(p + 6) as i32) + (1 as i32)) as i16);
    env.set_fix::<i16>(p + 6, __t3);
    __pc = 6;
    }
    8 => {
    __pc = if ((p != 0) && ((env.fix::<i16>(p + 4) as i32) != (0 as i32))) { 7 } else { 6 };
    }
    _ => { break; }
    }
    }
}

pub fn g009dac50_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
