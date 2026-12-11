pub fn g004242a0_fn_0(env: &mut Env, first: i32, second: i32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = second;
    env.set_g::<i32>(110, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = first;
    env.set_g::<i32>(109, __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
