pub fn g00e3b7d0_fn_0(env: &mut Env, object: u32, index: i32, bit: i32) -> () {
    let mut count: i32 = 0;
    let mut second: u32 = 0;
    let mut data: u32 = 0;
    let mut mask: u8 = 0;
    let mut value: u8 = 0;
    let mut __pc: u32 = 7;
    loop {
    match __pc {
    0 => {
    break;
    }
    1 => {
    let __t1 = ((((env.fix::<u8>(data + ((index as u32) * 1)) as u8) & ((!mask) as u8)) as u8) | (value as u8));
    env.set_fix::<u8>((data + ((index as u32) * 1)), __t1);
    __pc = 0;
    }
    2 => {
    value = (((2 as i32) << ((((bit as i32) * (2 as i32))) as u32)) as u8);
    __pc = 1;
    }
    3 => {
    mask = (((3 as i32) << ((((bit as i32) * (2 as i32))) as u32)) as u8);
    __pc = 2;
    }
    4 => {
    let __t2 = env.ptr_add(data, (((count as i32) * (48 as i32)) as i64));
    data = __t2;
    __pc = 3;
    }
    5 => {
    data = env.fix::<u32>(second + 28);
    __pc = 4;
    }
    6 => {
    second = env.fix::<u32>((((object + 16) + ((6 as u32) * 4)) as u32));
    __pc = 5;
    }
    7 => {
    count = env.fix::<i32>(env.fix::<u32>(object + 12) + 28);
    __pc = 6;
    }
    _ => { break; }
    }
    }
}
