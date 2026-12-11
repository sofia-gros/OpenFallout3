pub fn g005ad700_m_FUN_005ad700_0(env: &mut Env, this_: u32, requested: u32) -> () {
    let mut __pc: u32 = 9;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t2);
    __pc = 3;
    }
    5 => {
    __pc = 0;
    }
    6 => {
    let __t3 = (0 as u32);
    env.set_fix::<u32>(this_ + 4, __t3);
    __pc = 5;
    }
    7 => {
    let __sw: i64 = ((env.fix::<u8>(this_ + 0) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 6 } else if __sw == ((1 as i64) as i64) { 4 } else if __sw == ((2 as i64) as i64) { 2 } else { 0 };
    }
    8 => {
    let __t4 = (requested as u8);
    env.set_fix::<u8>(this_ + 0, __t4);
    __pc = 7;
    }
    9 => {
    __pc = if ((env.fix::<u8>(this_ + 0) as u32) != (requested as u32)) { 8 } else { 0 };
    }
    _ => { break; }
    }
    }
}
