pub fn g00ba2d60_fn_0(env: &mut Env, mut first: u32, last: u32, value: u32) -> () {
    let mut __pc: u32 = 4;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if (first != last) { 3 } else { 0 };
    }
    2 => {
    first = env.ptr_add(first, 1);
    __pc = 1;
    }
    3 => {
    let __t1 = env.fix::<i8>(value);
    env.set_fix::<i8>(first, __t1);
    __pc = 2;
    }
    4 => {
    __pc = if (first != last) { 3 } else { 0 };
    }
    _ => { break; }
    }
    }
}
