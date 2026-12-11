pub fn g005af6d0_fn_0(env: &mut Env) -> () {
    let mut count: u32 = 0;
    let mut remaining: i32 = 0;
    let mut node: u32 = 0;
    let mut item: u32 = 0;
    let mut __pc: u32 = 10;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = if ((node != PTR_NULL) && ((remaining as i32) > (0 as i32))) { 6 } else { 0 };
    }
    2 => {
    let __t1 = env.fix::<u32>(node + 4);
    node = __t1;
    __pc = 1;
    }
    3 => {
    remaining = ((remaining) - 1);
    __pc = 2;
    }
    4 => {
    let __t2 = true;
    env.set_fix::<bool>(item + 33, __t2);
    __pc = 3;
    }
    5 => {
    __pc = if (item != PTR_NULL) { 4 } else { 2 };
    }
    6 => {
    item = env.fix::<u32>(node + 8);
    __pc = 5;
    }
    7 => {
    node = env.gptr(77);
    __pc = 1;
    }
    8 => {
    remaining = (((count as u32) - (env.g::<u32>(76) as u32)) as i32);
    __pc = 7;
    }
    9 => {
    __pc = if ((count != 0) && ((count as u32) > (env.g::<u32>(76) as u32))) { 8 } else { 0 };
    }
    10 => {
    count = env.g::<u32>(75);
    __pc = 9;
    }
    _ => { break; }
    }
    }
}
