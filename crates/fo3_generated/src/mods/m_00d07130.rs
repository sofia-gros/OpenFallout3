pub fn g00d07130_m_RemoveEntry_0(env: &mut Env, this_: u32, apEntry: u32) -> () {
    let mut length: i32 = 0;
    let mut index: i32 = 0;
    let mut current: u32 = 0;
    let mut __pc: u32 = 14;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 4;
    }
    2 => {
    let __t1 = (((((env.fix::<u8>(this_ + 37) as i32) & (221 as i32)) as i32) | (17 as i32)) as u8);
    env.set_fix::<u8>(this_ + 37, __t1);
    __pc = 0;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(apEntry + 12, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>((env.fix::<u32>(this_ + 56) + ((index as u32) * 4)), __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = (-1);
    index = __t4;
    __pc = 1;
    }
    6 => {
    __pc = if ((index as i32) < (length as i32)) { 10 } else { 5 };
    }
    7 => {
    current = env.ptr_add(current, 4);
    __pc = 6;
    }
    8 => {
    index = ((index) + 1);
    __pc = 7;
    }
    9 => {
    __pc = 1;
    }
    10 => {
    __pc = if (env.fix::<u32>(current) == apEntry) { 9 } else { 8 };
    }
    11 => {
    current = env.fix::<u32>(this_ + 56);
    __pc = 10;
    }
    12 => {
    __pc = if ((length as i32) > (0 as i32)) { 11 } else { 5 };
    }
    13 => {
    index = 0;
    __pc = 12;
    }
    14 => {
    length = env.fix::<i32>(this_ + 60);
    __pc = 13;
    }
    _ => { break; }
    }
    }
}
