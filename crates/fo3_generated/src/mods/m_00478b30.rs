pub fn g00478b30_fn_0(env: &mut Env, input: u32, output: u32) -> () {
    let mut item: u32 = 0;
    let mut value: u32 = 0;
    let mut __pc: u32 = 8;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    env.set_fix::<i32>(output + 12, ((env.fix::<i32>(output + 12)) + 1));
    __pc = 0;
    }
    2 => {
    env.set_fix::<i32>(output + 12, ((env.fix::<i32>(output + 12)) + 1));
    __pc = 1;
    }
    3 => {
    let __t1 = value;
    env.set_fix::<u32>(output + 16, __t1);
    __pc = 2;
    }
    4 => {
    __pc = if ((env.fix::<i32>(output + 12) as i32) == (env.fix::<i32>(output + 20) as i32)) { 3 } else { 2 };
    }
    5 => {
    __pc = if (value != PTR_NULL) { 4 } else { 1 };
    }
    6 => {
    value = env.fix::<u32>(item + 8);
    __pc = 5;
    }
    7 => {
    __pc = if (item != PTR_NULL) { 6 } else { 1 };
    }
    8 => {
    item = env.fix::<u32>(input + 16);
    __pc = 7;
    }
    _ => { break; }
    }
    }
}
