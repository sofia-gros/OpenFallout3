pub fn g00e47400_m_FUN_00e47400_0(env: &mut Env, this_: u32, output: u32) -> u32 {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return output;
    __pc = 0;
    }
    2 => {
    let __t1 = env.fix::<u8>(this_ + 12);
    env.set_fix::<u8>(output, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
