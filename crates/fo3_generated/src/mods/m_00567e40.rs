pub fn g00567e40_m_FUN_00567e40_0(env: &mut Env, this_: u32, head: u32) -> u32 {
    let mut previous: u32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return head;
    __pc = 0;
    }
    2 => {
    __pc = if (previous != PTR_NULL) { 7 } else { 1 };
    }
    3 => {
    let __t1 = current;
    previous = __t1;
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = env.fix::<u32>(current + 4);
    env.set_fix::<u32>(previous + 4, __t2);
    __pc = 4;
    }
    6 => {
    __pc = if (this_ == current) { 5 } else { 3 };
    }
    7 => {
    current = env.fix::<u32>(previous + 4);
    __pc = 6;
    }
    8 => {
    previous = head;
    __pc = 2;
    }
    9 => {
    return env.fix::<u32>(this_ + 4);
    __pc = 8;
    }
    10 => {
    __pc = if (this_ == head) { 9 } else { 8 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
