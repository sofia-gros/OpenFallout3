// Static deflate tables transcribed from the canon bodies (0x00ba0ec0 body for
// extra/base/length/dist tables and the static distance tree; 0x00ba0cd0 body
// for the static literal/length tree).
pub const EXTRA_LBITS: [i32; 29] = [0,0,0,0,0,0,0,0,1,1,1,1,2,2,2,2,3,3,3,3,4,4,4,4,5,5,5,5,0];
pub const EXTRA_DBITS: [i32; 30] = [0,0,0,0,1,1,2,2,3,3,4,4,5,5,6,6,7,7,8,8,9,9,10,10,11,11,12,12,13,13];
pub const EXTRA_BLBITS: [i32; 19] = [0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,0,2,3,7];
pub const BL_ORDER: [u8; 19] = [16,17,18,0,8,7,9,6,10,5,11,4,12,3,13,2,14,1,15];
pub const BASE_LENGTH: [i32; 29] = [0,1,2,3,4,5,6,7,8,10,12,14,16,20,24,28,32,40,48,56,64,80,96,112,128,160,192,224,0];
pub const BASE_DIST: [i32; 30] = [0,1,2,3,4,6,8,12,16,24,32,48,64,96,128,192,256,384,512,768,1024,1536,2048,3072,4096,6144,8192,12288,16384,24576];
