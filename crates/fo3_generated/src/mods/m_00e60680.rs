pub fn g00e60680_m_GetNextIndex_0(env: &mut Env, this_: u32, index: i32) -> i32 {
    let mut next: i32 = 0;
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (-1);
    __pc = 0;
    }
    2 => {
    return next;
    __pc = 1;
    }
    3 => {
    __pc = if ((next as i32) < (env.fix::<i32>(this_ + 20) as i32)) { 2 } else { 1 };
    }
    4 => {
    next = ((index as i32) + (1 as i32));
    __pc = 3;
    }
    _ => { break; }
    }
    }
    return 0;
}
