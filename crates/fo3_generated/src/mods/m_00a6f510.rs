pub fn g00a6f510_fn_0(env: &mut Env, storage: u32) -> () {
    let flag: u32 = env.alloc(4);
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1: u32 = env.alloc(12);
    let _ = __t1;
    __pc = 0;
    }
    2 => {
    let __t2 = 1;
    env.set_fix::<i32>(flag + 0, __t2);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
