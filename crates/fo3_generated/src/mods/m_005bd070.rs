pub fn g005bd070_fn_0(env: &mut Env, record: u32, first: i32, second: u16, third: i32) -> () {
    let mut __pc: u32 = 3;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = third;
    env.set_fix::<i32>(record + 12, __t1);
    __pc = 0;
    }
    2 => {
    let __t2 = second;
    env.set_fix::<u16>(record + 8, __t2);
    __pc = 1;
    }
    3 => {
    let __t3 = first;
    env.set_fix::<i32>(record + 4, __t3);
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
