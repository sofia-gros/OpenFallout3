pub fn g005a1c20_fn_0(env: &mut Env, index: i32) -> u32 {
    let mut link: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    return (0 as u32);
    __pc = 0;
    }
    2 => {
    __pc = if (link != PTR_NULL) { 6 } else { 1 };
    }
    3 => {
    let __t1 = env.fix::<u32>(link + 4);
    link = __t1;
    __pc = 2;
    }
    4 => {
    return item;
    __pc = 3;
    }
    5 => {
    __pc = if ((item != PTR_NULL) && ((env.fix::<i32>(item + 20) as i32) == (index as i32))) { 4 } else { 3 };
    }
    6 => {
    item = env.fix::<u32>(link + 0);
    __pc = 5;
    }
    7 => {
    link = (env.obj_base(34, 8) as u32);
    __pc = 6;
    }
    8 => {
    __pc = if ((index as i32) >= (0 as i32)) { 7 } else { 1 };
    }
    _ => { break; }
    }
    }
    return PTR_NULL;
}
