pub fn g00aa2060_fn_0(env: &mut Env, aiFirst: i32, aiSecond: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = aiSecond;
    env.set_g::<i32>(4, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = aiFirst;
    env.set_g::<i32>(3, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
