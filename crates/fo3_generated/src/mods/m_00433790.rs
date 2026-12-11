pub fn g00433790_m_FUN_00433790_0(env: &mut Env, this_: u32, apItem: u32) -> () {
    let mut last: i32 = 0;
    let mut i: i32 = 0;
    let mut current: u32 = 0;
    let mut next: u32 = 0;
    let mut __pc: u32 = 18;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t4 = i;
    i = ((__t4) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (last as i32)) { 14 } else { 0 };
    }
    3 => {
    return;
    __pc = 1;
    }
    4 => {
    __pc = if (!(current != PTR_NULL)) { 3 } else { 1 };
    }
    5 => {
    return;
    __pc = 4;
    }
    6 => {
    let __t1 = apItem;
    env.set_fix::<u32>((env.fix::<u32>(this_ + 60) + ((i as u32) * 4)), __t1);
    __pc = 5;
    }
    7 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 8;
    }
    8 => {
    __pc = if ((i as i32) < (last as i32)) { 12 } else { 6 };
    }
    9 => {
    let __t2 = next;
    env.set_fix::<u32>((env.fix::<u32>(this_ + 60) + ((i as u32) * 4)), __t2);
    __pc = 7;
    }
    10 => {
    __pc = 6;
    }
    11 => {
    __pc = if ((!(next != PTR_NULL)) || ((env.fix::<u8>(next + 38) as i32) != (6 as i32))) { 10 } else { 9 };
    }
    12 => {
    next = env.fix::<u32>(env.fix::<u32>(this_ + 60) + ((((i as i32) + (1 as i32)) as u32) * 4));
    __pc = 11;
    }
    13 => {
    __pc = if (apItem == current) { 8 } else { 4 };
    }
    14 => {
    current = env.fix::<u32>(env.fix::<u32>(this_ + 60) + ((i as u32) * 4));
    __pc = 13;
    }
    15 => {
    i = 0;
    __pc = 2;
    }
    16 => {
    last = ((env.g::<i32>(17) as i32) - (1 as i32));
    __pc = 15;
    }
    17 => {
    return;
    __pc = 16;
    }
    18 => {
    __pc = if (!(apItem != PTR_NULL)) { 17 } else { 16 };
    }
    _ => { break; }
    }
    }
}
