pub fn g00a968e0_fn_0(env: &mut Env, this_ptr: u32, arg1: i32, param_2: u32, mut param_3: u8) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = param_2;
    env.set_fix::<u32>((env.ptr_add(this_ptr, (104 as i64)) as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = param_3;
    env.set_fix::<u8>((env.ptr_add(this_ptr, (108 as i64)) as u32), __t2);
    __pc = 1;
    }
    3 => {
    __pc = 2;
    }
    4 => {
    let __t3 = (16 as u8);
    param_3 = __t3;
    __pc = 3;
    }
    5 => {
    __pc = if ((param_3 as i32) >= (16 as i32)) { 4 } else { 3 };
    }
    _ => { break; }
    }
    }
}
