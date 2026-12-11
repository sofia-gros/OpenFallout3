pub fn g00e489b0_m_FUN_00e489b0_0(env: &mut Env, this_: u32) -> () {
    let mut i: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = 0;
    env.set_fix::<i32>(this_ + 48, __t1);
    __pc = 0;
    }
    2 => {
    let __t3 = i;
    i = ((__t3) + 1);
    __pc = 3;
    }
    3 => {
    __pc = if ((i as i32) < (32 as i32)) { 4 } else { 1 };
    }
    4 => {
    let __t2 = (-1);
    env.set_fix::<i32>(((this_ + 52) + ((i as u32) * 4)), __t2);
    __pc = 2;
    }
    5 => {
    i = 0;
    __pc = 3;
    }
    6 => {
    let __t4 = 2;
    env.set_fix::<i32>(this_ + 32, __t4);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
