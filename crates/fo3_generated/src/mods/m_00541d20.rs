pub fn g00541d20_m_FUN_00541d20_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (env.fix::<u32>(this_ + 80)).swap_bytes();
    env.set_fix::<u32>(this_ + 80, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (env.fix::<u32>(this_ + 64)).swap_bytes();
    env.set_fix::<u32>(this_ + 64, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (env.fix::<u32>(this_ + 60)).swap_bytes();
    env.set_fix::<u32>(this_ + 60, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.fix::<u32>(this_ + 56)).swap_bytes();
    env.set_fix::<u32>(this_ + 56, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (env.fix::<u32>(this_ + 52)).swap_bytes();
    env.set_fix::<u32>(this_ + 52, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (env.fix::<u32>(this_ + 48)).swap_bytes();
    env.set_fix::<u32>(this_ + 48, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (env.fix::<u32>(this_ + 44)).swap_bytes();
    env.set_fix::<u32>(this_ + 44, __t7);
    __pc = 6;
    }
    8 => {
    let __t8 = (env.fix::<u32>(this_ + 40)).swap_bytes();
    env.set_fix::<u32>(this_ + 40, __t8);
    __pc = 7;
    }
    9 => {
    let __t9 = (env.fix::<u32>(this_ + 24)).swap_bytes();
    env.set_fix::<u32>(this_ + 24, __t9);
    __pc = 8;
    }
    10 => {
    let __t10 = (env.fix::<u32>(this_ + 20)).swap_bytes();
    env.set_fix::<u32>(this_ + 20, __t10);
    __pc = 9;
    }
    11 => {
    let __t11 = (env.fix::<u32>(this_ + 0)).swap_bytes();
    env.set_fix::<u32>(this_ + 0, __t11);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
