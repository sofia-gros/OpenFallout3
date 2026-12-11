pub fn g007271d0_fn_0(env: &mut Env, p: u32, unused: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(p + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = (0 as i8);
    env.set_fix::<i8>(p + 4, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = (-1);
    env.set_fix::<i32>(p + 0, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
