pub fn g00d4f090_fn_0(env: &mut Env, a: i8, pData: u32) -> () {
    let mut __pc: u32 = 5;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 8;
    env.set_fix::<i32>((pData + ((0 as u32) * 4)), __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = 1;
    env.set_fix::<i32>((pData + ((1 as u32) * 4)), __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = 0;
    env.set_fix::<i32>((pData + ((0 as u32) * 4)), __t3);
    __pc = 0;
    }
    4 => {
    let __t4 = 0;
    env.set_fix::<i32>((pData + ((1 as u32) * 4)), __t4);
    __pc = 3;
    }
    5 => {
    __pc = if (a != 0) { 2 } else { 4 };
    }
    _ => { break; }
    }
    }
}
