pub fn g008d30f0_fn_0(env: &mut Env, n: i32) -> () {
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
    let __t1 = 2;
    env.set_g::<i32>(12, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    let __t2 = 3;
    env.set_g::<i32>(12, __t2);
    __pc = 3;
    }
    5 => {
    __pc = 0;
    }
    6 => {
    let __t3 = 2;
    env.set_g::<i32>(12, __t3);
    __pc = 5;
    }
    7 => {
    __pc = 0;
    }
    8 => {
    let __t4 = 1;
    env.set_g::<i32>(12, __t4);
    __pc = 7;
    }
    9 => {
    let __sw: i64 = ((n as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 8 } else if __sw == ((1 as i64) as i64) { 6 } else if __sw == ((4 as i64) as i64) { 4 } else { 2 };
    }
    _ => { break; }
    }
    }
}
