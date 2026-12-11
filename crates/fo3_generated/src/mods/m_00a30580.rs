pub fn g00a30580_m_IsNotInChain_0(env: &mut Env, this_: u32, pStart: u32) -> bool {
    let mut next: u32 = 0;
    let mut __pc: u32 = 8;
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
    __pc = if (next != 0) { 5 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>((env.ptr_add((next as u32), (88 as i64)) as u32));
    next = __t1;
    __pc = 2;
    }
    4 => {
    return false;
    __pc = 3;
    }
    5 => {
    __pc = if (next == this_) { 4 } else { 3 };
    }
    6 => {
    return true;
    __pc = 5;
    }
    7 => {
    __pc = if (next == 0) { 6 } else { 5 };
    }
    8 => {
    next = env.fix::<u32>((env.ptr_add((pStart as u32), (88 as i64)) as u32));
    __pc = 7;
    }
    _ => { break; }
    }
    }
    return false;
}
