pub fn g00799610_m_FUN_00799610_0(env: &mut Env, this_: u32, c: i8) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = c;
    env.set_fix::<i8>(env.fix::<u32>(this_ + 156) + 111, __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
