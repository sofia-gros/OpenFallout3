pub fn g00c81aa0_m_FUN_00c81aa0_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut t: u32 = 0;
    let mut __pc: u32 = 13;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if ((env.fix::<i32>(this_ + 36) as i32) != (0 as i32)) { 1 } else { 0 };
    }
    3 => {
    __pc = if (((t as u32) == (8 as u32)) || ((t as u32) == (29 as u32))) { 2 } else { 0 };
    }
    4 => {
    let __t1 = ((t as u32) & (7 as u32));
    t = __t1;
    __pc = 3;
    }
    5 => {
    let __t2 = env.fix::<u32>((((t as u32) + (28 as u32)) as u32));
    t = __t2;
    __pc = 4;
    }
    6 => {
    let __t3 = (0 as u32);
    t = __t3;
    __pc = 4;
    }
    7 => {
    __pc = if ((t as u32) != (0 as u32)) { 5 } else { 6 };
    }
    8 => {
    let __t4 = ((t as u32) + (16 as u32));
    t = __t4;
    __pc = 7;
    }
    9 => {
    let __t5 = (0 as u32);
    t = __t5;
    __pc = 4;
    }
    10 => {
    __pc = if ((t as u32) != (0 as u32)) { 8 } else { 9 };
    }
    11 => {
    t = env.fix::<u32>(p + 8);
    __pc = 10;
    }
    12 => {
    __pc = if (p != 0) { 11 } else { 0 };
    }
    13 => {
    p = env.fix::<u32>(this_ + 16);
    __pc = 12;
    }
    _ => { break; }
    }
    }
}

pub fn g00c81aa0_vdisp_1(env: &mut Env, obj: u32, a0: i32) -> () {
    let __v = env.fix::<u32>(obj);

    ()
}
