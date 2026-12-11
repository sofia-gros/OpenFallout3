pub fn g00b63bd0_fn_0(env: &mut Env, apObject: u32, aiValue: i32, c: i8) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = c;
    env.set_fix::<i8>(env.ptr_add((apObject as u32), (8 as i64)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = aiValue;
    env.set_fix::<i32>((env.ptr_add((apObject as u32), (4 as i64)) as u32), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
