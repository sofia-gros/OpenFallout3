pub fn g005ec420_m_FUN_005ec420_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 100, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 96, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 92, __t3);
    __pc = 2;
    }
    4 => {
    let __t4 = (env.gptr(11) as u32);
    env.set_fix::<u32>(this_ + 88, __t4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
}
