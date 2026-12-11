pub fn g005abc60_m_FUN_005abc60_0(env: &mut Env, this_: u32, a: i32) -> i32 {
    let mut old: i32 = 0;
    let mut r: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return r;
    __pc = 0;
    }
    2 => {
    let __t1 = r;
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 1;
    }
    3 => {
    r = (if ((old as i32) != (a as i32)) { old } else { 0 });
    __pc = 2;
    }
    4 => {
    old = env.fix::<i32>(this_ + 4);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
