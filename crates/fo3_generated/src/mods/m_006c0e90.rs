pub fn g006c0e90_fn_0(env: &mut Env, obj: u32, skip: bool) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 1;
    env.set_fix::<i32>(obj + 16, __t1);
    __pc = 0;
    }
    2 => {
    __pc = if ((!skip) && (obj != PTR_NULL)) { 1 } else { 0 };
    }
    _ => { break; }
    }
    }
}
