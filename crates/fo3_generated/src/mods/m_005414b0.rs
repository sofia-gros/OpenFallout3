pub fn g005414b0_m_FUN_005414b0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 12;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u32>(this_ + 32) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 32, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<u32>(this_ + 28) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 28, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<u32>(this_ + 24) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 24, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.fix::<u16>(this_ + 22)).swap_bytes();
    env.set_fix::<u16>(this_ + 22, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.fix::<u16>(this_ + 20)).swap_bytes();
    env.set_fix::<u16>(this_ + 20, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.fix::<u16>(this_ + 18)).swap_bytes();
    env.set_fix::<u16>(this_ + 18, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (env.fix::<u16>(this_ + 16)).swap_bytes();
    env.set_fix::<u16>(this_ + 16, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (env.fix::<u16>(this_ + 14)).swap_bytes();
    env.set_fix::<u16>(this_ + 14, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.fix::<u16>(this_ + 12)).swap_bytes();
    env.set_fix::<u16>(this_ + 12, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = (env.fix::<u16>(this_ + 10)).swap_bytes();
    env.set_fix::<u16>(this_ + 10, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (env.fix::<u16>(this_ + 8)).swap_bytes();
    env.set_fix::<u16>(this_ + 8, __t11);
    __pc = 10;
    }
    12 => {
    let __t12 = (((env.fix::<u32>(this_ + 4) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 4, __t12);
    __pc = 11;
    }
    _ => { break; }
    }
    }
}
