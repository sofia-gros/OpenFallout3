pub fn g005adce0_fn_0(env: &mut Env, aIndex: i32) -> i32 {
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return 100;
    __pc = 0;
    }
    2 => {
    return env.g::<i32>(3);
    __pc = 1;
    }
    3 => {
    return env.g::<i32>(2);
    __pc = 2;
    }
    4 => {
    return env.g::<i32>(1);
    __pc = 3;
    }
    5 => {
    return env.g::<i32>(0);
    __pc = 4;
    }
    6 => {
    return 0;
    __pc = 5;
    }
    7 => {
    let __sw: i64 = ((aIndex as i64) as i64);
    __pc = if __sw == ((0 as i64) as i64) { 6 } else if __sw == ((1 as i64) as i64) { 5 } else if __sw == ((2 as i64) as i64) { 4 } else if __sw == ((3 as i64) as i64) { 3 } else if __sw == ((4 as i64) as i64) { 2 } else { 1 };
    }
    _ => { break; }
    }
    }
    return 0;
}
