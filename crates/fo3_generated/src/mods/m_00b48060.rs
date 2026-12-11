pub fn g00b48060_m_FUN_00b48060__0(env: &mut Env, this_: u32, a: i32, b: i8) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = b;
    env.set_fix::<i8>(this_ + 100, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<i32>(this_ + 108, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
