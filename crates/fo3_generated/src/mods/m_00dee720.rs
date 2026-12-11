pub fn g00dee720_fn_0(env: &mut Env, aiUnused: i32, apData: u32) -> () {
    let mut __pc: u32 = 2;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 60;
    env.set_fix::<i32>((apData as u32), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 7;
    env.set_fix::<i32>((env.ptr_add((apData as u32), (4 as i64)) as u32), __t2);
    __pc = 1;
    }
    _ => { break; }
    }
    }
}
