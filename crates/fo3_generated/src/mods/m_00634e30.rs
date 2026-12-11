pub fn g00634e30_m_FUN_00634e30_0(env: &mut Env, this_: u32, id: i32, value: i32) -> () {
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
    let __t1 = value;
    env.set_fix::<i32>(this_ + 44, __t1);
    __pc = 1;
    }
    3 => {
    __pc = 0;
    }
    4 => {
    let __t2 = value;
    env.set_fix::<i32>(this_ + 40, __t2);
    __pc = 3;
    }
    5 => {
    let __sw: i64 = ((id as i64) as i64);
    __pc = if __sw == ((11 as i64) as i64) { 4 } else if __sw == ((12 as i64) as i64) { 2 } else { 0 };
    }
    _ => { break; }
    }
    }
}
