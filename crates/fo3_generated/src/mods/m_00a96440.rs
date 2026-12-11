pub fn g00a96440_m_SetField_0(env: &mut Env, this_: u32, pNew: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = pNew;
    env.set_fix::<u32>(this_ + 76, __t1);
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
