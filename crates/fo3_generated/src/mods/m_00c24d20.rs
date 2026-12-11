pub fn g00c24d20_m_FUN_00c24d20_0(env: &mut Env, this_: u32) -> () {
    let mut i: u16 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<u16>(this_ + 80);
    env.set_fix::<u16>(this_ + 122, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u16);
    env.set_fix::<u16>(this_ + 120, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = i;
    env.set_fix::<u16>(this_ + 80, __t3);
    __pc = 2;
    }
    4 => {
    __pc = if ((i as u16) < (env.fix::<u16>(this_ + 122) as u16)) { 3 } else { 2 };
    }
    5 => {
    __pc = if ((i as u16) < (env.fix::<u16>(this_ + 122) as u16)) { 9 } else { 4 };
    }
    6 => {
    i = ((i) + 1);
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 4;
    }
    9 => {
    __pc = if ((env.fix::<u16>(this_ + 80) as u16) <= (env.fix::<u16>(this_ + 122) as u16)) { 8 } else { 7 };
    }
    10 => {
    let __t4 = ((env.fix::<u16>(this_ + 120) as u16) + (env.fix::<u16>(this_ + 122) as u16));
    env.set_fix::<u16>(this_ + 80, __t4);
    __pc = 5;
    }
    11 => {
    i = env.fix::<u16>(this_ + 80);
    __pc = 10;
    }
    12 => {
    let __t5 = ((env.fix::<u16>(this_ + 120) as u16) + (env.fix::<u16>(this_ + 80) as u16));
    env.set_fix::<u16>(this_ + 80, __t5);
    __pc = 2;
    }
    13 => {
    __pc = if ((env.fix::<u16>(this_ + 80) as u16) < (env.fix::<u16>(this_ + 122) as u16)) { 11 } else { 12 };
    }
    _ => { break; }
    }
    }
}

pub fn g00c24d20_vdisp_1(env: &mut Env, obj: u32, a0: u16) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
