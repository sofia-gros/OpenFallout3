pub fn g00904560_m_Init_1(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 2147483648;
    env.set_fix::<u32>(this_ + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}

pub fn g00904560_m_FUN_00904560_0(env: &mut Env, this_: u32, arg0: i32) -> () {
    let mut __pc: u32 = 20;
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
    __pc = 2;
    }
    4 => {
    __pc = 3;
    }
    5 => {
    __pc = 4;
    }
    6 => {
    __pc = 5;
    }
    7 => {
    __pc = 6;
    }
    8 => {
    __pc = 7;
    }
    9 => {
    __pc = 8;
    }
    10 => {
    __pc = 9;
    }
    11 => {
    __pc = 10;
    }
    12 => {
    __pc = 11;
    }
    13 => {
    __pc = 12;
    }
    14 => {
    let __t1 = (0 as u16);
    env.set_fix::<u16>(this_ + 156, __t1);
    __pc = 13;
    }
    15 => {
    let __t2 = (-47);
    env.set_fix::<i32>(this_ + 152, __t2);
    __pc = 14;
    }
    16 => {
    __pc = 15;
    }
    17 => {
    __pc = 16;
    }
    18 => {
    __pc = 17;
    }
    19 => {
    let __t3 = env.obj_base(74, 0);
    env.set_fix::<u32>(this_ + 0, __t3);
    __pc = 18;
    }
    20 => {
    let __t4 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t4);
    __pc = 19;
    }
    _ => { break; }
    }
    }
}
