pub fn g007abcd0_m_FUN_007abcd0_0(env: &mut Env, this_: u32, unused1: i32, value: u8) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.g::<f32>(53);
    env.set_fix::<f32>(this_ + 528, __t1);
    __pc = 0;
    }
    2 => {
    return;
    __pc = 1;
    }
    3 => {
    __pc = if (value != 0) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
}
