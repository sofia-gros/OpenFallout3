pub fn g0044f140_m_FUN_0044f140_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 40, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u16);
    env.set_fix::<u16>(this_ + 26, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 36, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (0 as u32);
    env.set_fix::<u32>(this_ + 28, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(this_ + 32, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = env.g::<u16>(2);
    env.set_fix::<u16>(this_ + 24, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = env.g::<f32>(1);
    env.set_fix::<f32>(this_ + 20, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (100 as u16);
    env.set_fix::<u16>(this_ + 18, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (0 as u16);
    env.set_fix::<u16>(this_ + 16, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = (0 as u16);
    env.set_fix::<u16>(this_ + 14, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (1 as u16);
    env.set_fix::<u16>(this_ + 12, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = (0 as u16);
    env.set_fix::<u16>(this_ + 10, __t12);
    __pc = 11;
    }
    13 => {
    let __t13 = (env.x87_to_i64((env.g::<f32>(0) as f64)) as u16);
    env.set_fix::<u16>(this_ + 8, __t13);
    __pc = 12;
    }
    14 => {
    let __t14 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t14);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
