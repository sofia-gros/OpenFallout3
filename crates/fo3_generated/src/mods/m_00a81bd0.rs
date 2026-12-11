pub fn g00a81bd0_m_FUN_00a81bd0_0(env: &mut Env, this_: u32) -> () {
    let mut __pc: u32 = 7;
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
    let __t1 = (env.obj_base(52, 4) as u32);
    env.set_fix::<u32>(this_ + 0, __t1);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
