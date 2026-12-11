pub fn g00423890_m_FUN_00423890_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u32>(this_ + 24) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 24, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<u32>(this_ + 20) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 20, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<u32>(this_ + 16) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 16, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (((env.fix::<u32>(this_ + 12) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 12, __t4);
    __pc = 3;
    }
    5 => {
    let __t5 = (((env.fix::<u32>(this_ + 8) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 8, __t5);
    __pc = 4;
    }
    6 => {
    let __t6 = (((env.fix::<u32>(this_ + 4) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 4, __t6);
    __pc = 5;
    }
    7 => {
    let __t7 = (((env.fix::<u32>(this_ + 0) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 0, __t7);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
