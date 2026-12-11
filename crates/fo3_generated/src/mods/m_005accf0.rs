pub fn g005accf0_m_FUN_005accf0_0(env: &mut Env, this_: u32, a2: i32) -> () {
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
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 4, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = 0;
    env.set_fix::<i32>(this_ + 8, __t2);
    __pc = 2;
    }
    4 => {
    __pc = 0;
    }
    5 => {
    let __t3 = 0;
    env.set_fix::<i32>(this_ + 8, __t3);
    __pc = 4;
    }
    6 => {
    let __sw: i64 = ((env.fix::<i8>(this_ + 0) as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 5 } else if __sw == ((2 as i64) as i64) { 5 } else if __sw == ((3 as i64) as i64) { 5 } else if __sw == ((4 as i64) as i64) { 5 } else if __sw == ((5 as i64) as i64) { 5 } else if __sw == ((6 as i64) as i64) { 5 } else if __sw == ((1 as i64) as i64) { 3 } else { 0 };
    }
    7 => {
    let __t4 = (a2 as i8);
    env.set_fix::<i8>(this_ + 0, __t4);
    __pc = 6;
    }
    8 => {
    __pc = if ((a2 as i32) != (env.fix::<i8>(this_ + 0) as i32)) { 7 } else { 0 };
    }
    _ => { break; }
    }
    }
}
