pub fn g00478a50_fn_0(env: &mut Env, a1: u32, a2: u32) -> () {
    let mut eax: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = env.fix::<i32>(a2 + 12);
    env.set_fix::<i32>(a2 + 12, ((__t1) + 1));
    __pc = 0;
    }
    2 => {
    __pc = if ((eax != PTR_NULL) && (env.fix::<i32>(eax + 8) != 0)) { 1 } else { 0 };
    }
    3 => {
    eax = env.fix::<u32>(a1 + 16);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
