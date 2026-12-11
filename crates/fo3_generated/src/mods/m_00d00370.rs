pub fn g00d00370_fn_0(env: &mut Env, arr: u32) -> () {
    let mut i: i32 = 0;
    let mut count: i32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    i = ((i) - 1);
    __pc = 2;
    }
    2 => {
    __pc = if ((i as i32) >= (0 as i32)) { 7 } else { 0 };
    }
    3 => {
    __pc = 1;
    }
    4 => {
    __pc = if ((count as i32) > (0 as i32)) { 3 } else { 1 };
    }
    5 => {
    count = ((env.fix::<i32>(arr + 4) as i32) - (i as i32));
    __pc = 4;
    }
    6 => {
    let __t1 = env.fix::<i32>(arr + 4);
    env.set_fix::<i32>(arr + 4, ((__t1) - 1));
    __pc = 5;
    }
    7 => {
    __pc = if (!(env.fix::<u32>(env.fix::<u32>(arr + 0) + ((i as u32) * 4)) != PTR_NULL)) { 6 } else { 1 };
    }
    8 => {
    i = ((env.fix::<i32>(arr + 4) as i32) - (1 as i32));
    __pc = 2;
    }
    _ => { break; }
    }
    }
}
