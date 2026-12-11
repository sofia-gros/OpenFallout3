pub fn g00bf3930_fn_0(env: &mut Env, p: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (34 as u8);
    env.set_fix::<u8>(p, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    let __t2 = (39 as u8);
    env.set_fix::<u8>(p, __t2);
    __pc = 3;
    }
    5 => {
    let __sw: i64 = ((env.fix::<u8>(p) as i64) as i64);
    __pc = if __sw == ((145 as i64) as i64) { 4 } else if __sw == ((146 as i64) as i64) { 4 } else if __sw == ((147 as i64) as i64) { 2 } else if __sw == ((148 as i64) as i64) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}
