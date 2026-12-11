pub fn g007561e0_m_FUN_007561e0_0(env: &mut Env, this_: u32, i: i32) -> i32 {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return env.fix::<i32>((this_ + 476) + ((i as u32) * 4));
    __pc = 0;
    }
    _ => { break; }
    }
    }
    return 0;
}
