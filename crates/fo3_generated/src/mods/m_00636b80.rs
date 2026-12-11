pub fn g00636b80_m_FUN_00636b80_0(env: &mut Env, this_: u32, index: u32) -> bool {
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
    env.set_fix::<i32>(index, ((env.fix::<i32>(index)) + 1));
    __pc = 3;
    }
    3 => {
    __pc = if ((env.fix::<i32>(index) as i32) < (16 as i32)) { 5 } else { 1 };
    }
    4 => {
    return false;
    __pc = 2;
    }
    5 => {
    __pc = if (!(env.fix::<u32>((this_ + 40) + ((env.fix::<i32>(index) as u32) * 4)) != PTR_NULL)) { 4 } else { 2 };
    }
    6 => {
    let __t1 = 0;
    env.set_fix::<i32>(index, __t1);
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return false;
}
