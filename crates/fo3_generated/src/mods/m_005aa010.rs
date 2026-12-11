pub fn g005aa010_m_FUN_005aa010_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (((env.fix::<u32>(this_ + 12) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (((env.fix::<u32>(this_ + 20) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 20, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (((env.fix::<u32>(this_ + 4) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 4, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (((env.fix::<u32>(this_ + 0) as u32)).swap_bytes() as u32);
    env.set_fix::<u32>(this_ + 0, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
