pub fn g0050c980_m_FUN_0050c980_0(env: &mut Env, this_: u32) -> u32 {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    return (this_ + 48);
    __pc = 1;
    }
    3 => {
    __pc = if (this_ != PTR_NULL) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
