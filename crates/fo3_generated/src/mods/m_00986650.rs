pub fn g00986650_m_FUN_00986650_0(env: &mut Env, this_: u32, value: i32, a: u32, b: u32) -> u32 {
    let mut pb: u16 = 0;
    let mut pa: u16 = 0;
    let mut __pc: u32 = 9;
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
    let __t1 = value;
    env.set_fix::<i32>(this_ + 12, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = b;
    env.set_fix::<u32>(this_ + 20, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = a;
    env.set_fix::<u32>(this_ + 16, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (if ((pa as u16) < (pb as u16)) { pa } else { pb });
    env.set_fix::<u16>(this_ + 24, __t4);
    __pc = 4;
    }
    6 => {
    pb = env.fix::<u16>(b + 150);
    pa = env.fix::<u16>(a + 150);
    __pc = 5;
    }
    7 => {
    let __t5 = env.obj_base(0, 0);
    env.set_fix::<u32>(this_ + 0, __t5);
    __pc = 6;
    }
    8 => {
    let __t6 = 1;
    env.set_fix::<i32>(this_ + 8, __t6);
    __pc = 7;
    }
    9 => {
    let __t7 = (1 as u16);
    env.set_fix::<u16>(this_ + 6, __t7);
    __pc = 8;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
