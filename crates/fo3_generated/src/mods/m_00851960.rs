pub fn g00851960_m_DisableEntry_0(env: &mut Env, this_: u32, index: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = (1 as u8);
    env.set_fix::<u8>(this_ + 204, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as u8);
    env.set_fix::<u8>((env.fix::<u32>(this_ + 196) + ((index as u32) * 20)) + 8, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
