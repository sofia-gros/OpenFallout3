pub fn g00afc6f0_m_FUN_00afc6f0_0(env: &mut Env, this_: u32, x: i32, y: i8) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = y;
    env.set_fix::<i8>(this_ + 100, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = x;
    env.set_fix::<i32>(this_ + 96, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
