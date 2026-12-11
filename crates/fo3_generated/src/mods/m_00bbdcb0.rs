pub fn g00bbdcb0_fn_0(env: &mut Env, mut first: u32, last: u32, value: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    first = env.ptr_add(first, 4);
    __pc = 2;
    }
    2 => {
    __pc = if (first != last) { 3 } else { 0 };
    }
    3 => {
    let __t1 = (value as u32);
    env.set_fix::<u32>(first, __t1);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
