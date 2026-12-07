use crate::vv112_640000::m4::*;
#[test]
fn meter_timer() { let mut l=Vec::new(); meter_timer_traits(1.0,0.5,100,0.0,&mut l); assert_eq!(l.len(),3); let mut l2=Vec::new(); meter_timer_traits(0.0,0.5,100,50.0,&mut l2); assert_eq!(l2.len(),1); }
#[test]
fn subtitle_category() { let mut l=Vec::new(); assert!(enqueue_subtitle(Some("hi"),true,0.0,0.1,false,5,5,7,42,&mut l)); assert!(l.iter().any(|s| s.contains("category=0"))); assert!(l.iter().any(|s| s=="record.values=7")); assert!(l.iter().any(|s| s=="record.stamp=42")); let mut l2=Vec::new(); assert!(enqueue_subtitle(Some("hi"),true,2000.0,0.1,true,5,5,0,0,&mut l2)); assert!(l2.iter().any(|s| s.contains("category=2147483647"))); }
#[test]
fn heading_wrap() { let r=heading_angle((3.0,0.0,0.0),(0.0,0.0,0.0),3.0,0.0,10.0,20.0,100.0,1.0,1.0); assert!((r-103.0).abs()<1e-4); }
#[test]
fn camera_frustum() { let mut l=Vec::new(); let f=crate::vv112_640000::m5::build_camera(100.0,1.0,false,0,800,600,90.0,1.0,&mut l); assert!(f[1]>0.0 && f[0]<0.0); }
