pub fn g00a8afc0_fn_0(env: &mut Env, apNode: u32) -> () {
    let mut node: u32 = 0;
    let mut __pc: u32 = 11;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    __pc = 0;
    }
    2 => {
    let __t1 = (0 as u32);
    env.set_fix::<u32>(node + 32, __t1);
    __pc = 1;
    }
    3 => {
    let __t2 = node;
    env.set_gptr(3, __t2);
    __pc = 2;
    }
    4 => {
    let __t3 = env.gptr(3);
    env.set_fix::<u32>(node + 28, __t3);
    __pc = 3;
    }
    5 => {
    let __t4 = node;
    env.set_fix::<u32>(env.gptr(3) + 32, __t4);
    __pc = 4;
    }
    6 => {
    let __t5 = (0 as u32);
    env.set_fix::<u32>(node + 28, __t5);
    __pc = 3;
    }
    7 => {
    __pc = if (env.gptr(3) != 0) { 5 } else { 6 };
    }
    8 => {
    let __t6 = node;
    env.set_gptr(2, __t6);
    __pc = 7;
    }
    9 => {
    __pc = if (env.gptr(2) == 0) { 8 } else { 7 };
    }
    10 => {
    __pc = 9;
    }
    11 => {
    node = (apNode as u32);
    __pc = 10;
    }
    _ => { break; }
    }
    }
}
