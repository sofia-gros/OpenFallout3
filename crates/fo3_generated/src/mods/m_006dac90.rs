pub fn g006dac90_fn_0(env: &mut Env, p: u32, a: i8, b: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = b;
    env.set_fix::<i32>(p + 8, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = a;
    env.set_fix::<i8>(p + 4, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
