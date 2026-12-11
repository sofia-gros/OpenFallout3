pub fn g00631df0_m_FUN_00631df0_0(env: &mut Env, this_: u32) -> bool {
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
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
    i = ((i) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (17 as i32)) { 5 } else { 1 };
    }
    4 => {
    return false;
    __pc = 2;
    }
    5 => {
    __pc = if (!(env.fix::<u32>((this_ + 40) + ((i as u32) * 4)) != PTR_NULL)) { 4 } else { 2 };
    }
    6 => {
    i = 0;
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
