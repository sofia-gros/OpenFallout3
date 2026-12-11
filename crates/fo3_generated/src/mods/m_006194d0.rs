pub fn g006194d0_fn_0(env: &mut Env, value: i32) -> () {
    let mut obj: u32 = 0;
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i32>(obj + 24, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((obj != PTR_NULL) && (env.fix::<i8>(obj + 0) != 0)) { 1 } else { 0 };
    }
    3 => {
    obj = (env.gptr(1) as u32);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
