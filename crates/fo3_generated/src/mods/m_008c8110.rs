pub fn g008c8110_m_FUN_008c8110_0(env: &mut Env, this_: u32, a: i32, b: i32, c: i32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.cell::<u8>(75, ((c as u32) * 1) as usize);
    env.set_fix::<u8>(this_ + 30, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = c;
    env.set_fix::<i32>(this_ + 24, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = a;
    env.set_fix::<i32>(this_ + 40, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (b as u16);
    env.set_fix::<u16>(this_ + 12, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = 0;
    env.set_fix::<i32>(this_ + 24, __t5);
    __pc = 0;
    }
    6 => {
    let __t6 = (0 as u8);
    env.set_fix::<u8>(this_ + 30, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = 0;
    env.set_fix::<i32>(this_ + 40, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (0 as u16);
    env.set_fix::<u16>(this_ + 12, __t8);
    __pc = 7;
    }
    9 => {
    __pc = if ((a != 0) && (b != 0)) { 4 } else { 8 };
    }
    _ => { break; }
    }
    }
}
