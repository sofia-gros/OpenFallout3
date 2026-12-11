pub fn g00a30750_m_FUN_00a30750_0(env: &mut Env, this_: u32) -> () {
    let mut p: u32 = 0;
    let mut __pc: u32 = 16;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = if (p != env.obj_base(33, 4)) { 1 } else { 0 };
    }
    3 => {
    let __t1 = env.fix::<u32>((this_ + 0) + ((0 as u32) * 4));
    p = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = if (p != env.obj_base(33, 4)) { 4 } else { 3 };
    }
    6 => {
    let __t2 = env.fix::<u32>((this_ + 0) + ((1 as u32) * 4));
    p = __t2;
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = if (p != env.obj_base(33, 4)) { 7 } else { 6 };
    }
    9 => {
    let __t3 = env.fix::<u32>((this_ + 0) + ((2 as u32) * 4));
    p = __t3;
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    __pc = if (p != env.obj_base(33, 4)) { 10 } else { 9 };
    }
    12 => {
    let __t4 = env.fix::<u32>((this_ + 0) + ((3 as u32) * 4));
    p = __t4;
    __pc = 11;
    }
    13 => {
    __pc = 12;
    }
    14 => {
    __pc = if (p != env.obj_base(33, 4)) { 13 } else { 12 };
    }
    15 => {
    let __t5 = env.fix::<u32>((this_ + 0) + ((4 as u32) * 4));
    p = __t5;
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    _ => { break; }
    }
    }
}
