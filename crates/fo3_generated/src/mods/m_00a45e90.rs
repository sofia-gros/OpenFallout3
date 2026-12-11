pub fn g00a45e90_fn_0(env: &mut Env, sections: u32, num: i32) -> () {
    let mut i: i32 = 0;
    let mut s: u32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) + 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) < (num as i32)) { 5 } else { 0 };
    }
    3 => {
    let __t1 = env.fix::<i32>(s + 44);
    env.set_fix::<i32>(s + 36, __t1);
    __pc = 1;
    }
    4 => {
    let __t2 = env.fix::<i32>(s + 40);
    env.set_fix::<i32>(s + 44, __t2);
    __pc = 3;
    }
    5 => {
    s = (sections + ((i as u32) * 48));
    __pc = 4;
    }
    6 => {
    i = 0;
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
