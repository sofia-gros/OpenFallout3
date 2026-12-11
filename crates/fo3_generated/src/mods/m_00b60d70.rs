pub fn g00b60d70_fn_0(env: &mut Env, self_: u32, arg1: i32, value: i32) -> () {
    let mut __pc: u32 = 1;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = value;
    env.set_fix::<i32>((env.ptr_add((self_ as u32), (144 as i64)) as u32), __t1);
    __pc = 0;
    }
    _ => { break; }
    }
    }
}
