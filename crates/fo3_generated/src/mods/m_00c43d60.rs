pub fn g00c43d60_m_InitSelfPointer_0(env: &mut Env, this_: u32, aiUnused: i32) -> i8 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (1 as i8);
    __pc = 0;
    }
    2 => {
    let __t1 = (this_ as i32);
    env.set_fix::<i32>(this_ + 264, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return 0;
}
