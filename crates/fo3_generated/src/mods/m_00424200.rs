pub fn g00424200_m_FUN_00424200_0(env: &mut Env, this_: u32, index: u32, value: bool) -> () {
    let mut group: u32 = 0;
    let mut mask: u32 = 0;
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((env.fix::<u32>(((this_ + 32) + ((group as u32) * 4))) as u32) | (mask as u32));
    env.set_fix::<u32>(((this_ + 32) + ((group as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 56, __t2);
    __pc = 1;
    }
    3 => {
    __pc = if ((((env.fix::<u32>((this_ + 32) + ((group as u32) * 4)) as u32) & (mask as u32)) as u32) == (0 as u32)) { 2 } else { 1 };
    }
    4 => {
    let __t3 = ((env.fix::<u32>(((this_ + 32) + ((group as u32) * 4))) as u32) & ((!mask) as u32));
    env.set_fix::<u32>(((this_ + 32) + ((group as u32) * 4)), __t3);
    __pc = 0;
    }
    5 => {
    let __t4 = 0;
    env.set_fix::<i32>(this_ + 56, __t4);
    __pc = 4;
    }
    6 => {
    __pc = if (((env.fix::<u32>((this_ + 32) + ((group as u32) * 4)) as u32) & (mask as u32)) != 0) { 5 } else { 4 };
    }
    7 => {
    __pc = if value { 3 } else { 6 };
    }
    8 => {
    mask = ((1 as u32) << ((((index as u32) & (31 as u32))) as u32));
    __pc = 7;
    }
    9 => {
    group = ((index as u32) >> ((5) as u32));
    __pc = 8;
    }
    _ => { break; }
    }
    }
}
