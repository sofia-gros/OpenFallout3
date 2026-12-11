pub fn g00607520_m_FUN_00607520_0(env: &mut Env, this_: u32) -> () {
    let mut s: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    __pc = 1;
    }
    3 => {
    let __t1 = (3 as u32);
    env.set_fix::<u32>(s + 3108, __t1);
    __pc = 2;
    }
    4 => {
    __pc = 1;
    }
    5 => {
    let __t2 = (0 as u32);
    env.set_fix::<u32>(s + 3108, __t2);
    __pc = 4;
    }
    6 => {
    let __sw: i64 = ((env.fix::<u32>(s + 3108) as i64) as i64);
    __pc = if __sw == ((1 as i64) as i64) { 5 } else if __sw == ((2 as i64) as i64) { 3 } else { 1 };
    }
    7 => {
    __pc = 6;
    }
    8 => {
    s = env.fix::<u32>(this_ + 0);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
