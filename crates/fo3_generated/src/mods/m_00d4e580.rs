pub fn g00d4e580_fn_0(env: &mut Env, a1: i8, a2: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 48;
    env.set_fix::<i32>((a2 + ((0 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 6;
    env.set_fix::<i32>((a2 + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>((a2 + ((0 as u32) * 4)), __t3);
    __pc = 0;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>((a2 + ((1 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    __pc = if (a1 != 0) { 2 } else { 4 };
    }
    _ => { break; }
    }
    }
}
