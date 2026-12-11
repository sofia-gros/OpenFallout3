pub fn g00e3b770_m_FUN_00e3b770_0(env: &mut Env, this_: u32, unused: i32, result: u32) -> () {
    let mut size: i32 = 0;
    let mut stride: i32 = 0;
    let mut aligned: i32 = 0;
    let mut __pc: u32 = 6;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((aligned as i32) + (((stride as i32) * (8 as i32)) as i32));
    env.set_fix::<i32>(result + 0, __t1);
    __pc = 0;
    }
    2 => {
    aligned = ((((size as i32) + (3 as i32)) as i32) & ((!3) as i32));
    __pc = 1;
    }
    3 => {
    let __t2 = ((stride as i32) + (((size as i32) * (2 as i32)) as i32));
    stride = __t2;
    __pc = 2;
    }
    4 => {
    let __t3 = stride;
    env.set_fix::<i32>(result + 4, __t3);
    __pc = 3;
    }
    5 => {
    stride = ((size as i32) * (6 as i32));
    __pc = 4;
    }
    6 => {
    size = env.fix::<i32>(this_ + 28);
    __pc = 5;
    }
    _ => { break; }
    }
    }
}
