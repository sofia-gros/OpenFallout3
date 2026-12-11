pub fn g00aa73d0_m_FUN_00aa73d0_0(env: &mut Env, this_: u32, arg0: u32) -> bool {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return true;
    __pc = 0;
    }
    2 => {
    let __t1 = this_;
    env.set_fix::<u32>(this_ + 264, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return false;
}
