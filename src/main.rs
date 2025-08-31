use std::fmt::Debug;

use negative_impl::negative_impl;
trait Some_Trait {}

trait Shape {
    fn print(&self);
}
#[derive(Debug)]
struct Circle;
#[derive(Debug)]
struct Rectangle;

impl Shape for Circle {
    fn print(&self) {
        println!("{:?}", self)
    }
}
impl Shape for Rectangle {
    fn print(&self) {
        println!("{:?}", self)
    }
}

struct ABC;
#[negative_impl]
impl !Send for ABC {} // send indicates wether a type can be safely transfered acrros the threads

#[negative_impl]
impl !Sync for ABC {} // async signifies wehtere the references of a type can be safely shared between the threads

// create un sized struct
struct Unsized_Struct<T: ?Sized> {
    sized_field_1: i32,
    unsized_field: T, // must be the last field
}
fn main() {
    // sized tpyes
    println!("i32 size is: {}", size_of::<i32>()); // 4 bytes
    println!("(i32,i32) size is: {}", size_of::<(i32, i32)>()); // 12 bytes
    println!("[i32, 3] size is: {}", size_of::<[i32; 3]>()); // 16 bytes

    // with struct
    struct Point {
        x: bool,
        y: i64,
    }

    println!("size of struct point {}", size_of::<Point>()); // 16 bytes
    println!("i32 ref {}", size_of::<&i32>()); // 8 bytes
    println!("i32 mutable ref {}", size_of::<&mut i32>()); // 8 bytes

    // fn pointers
    println!("fn(i32) -> i32: {}", size_of::<fn(i32) -> i32>()); // 8 bytes

    // ******* Unsized Types
    // println!("[i32] size is: {}", size_of::<[i32]>()); // the size for values of type `[i32]` cannot be known at compilation time
    println!("[i32] size is: {}", size_of::<&[i32]>()); // fix by adding a reference 
    // println!("[i32] size is: {}", size_of::<str>()); // the size for values of type `str` cannot be known at compilation time
    println!("[i32] size is: {}", size_of::<&str>()); // fix by adding a reference
    // println!("size of tra it object is: {}", size_of::<dyn Some_Trait>()); // he size for values of type `dyn Some_Trait` cannot be known at compilation time
    println!("size of tra it object is: {}", size_of::<&dyn Some_Trait>()); // fix by adding a reference

    println!(
        "size of a reference to sized type: {}",
        size_of::<&[i32; 3]>()
    ); // 8
    println!(
        "size of a reference to unsized type: {}",
        size_of::<&[i32]>()
    ); // 16

    println!("size of &Circle is {}", size_of::<&Circle>()); // 8 bytes
    println!("size of &Rectangle is {}", size_of::<&Rectangle>()); // 8 bytes
    println!("size of &Rectangle is {}", size_of::<&Rectangle>()); // 8 bytes
    println!("size of &dyn Shae is {}", size_of::<&dyn Shape>()); // 16 bytes

    let x: i32 = Default::default();
    println!("{}", x); // 0

    let unsized_struct_instance = Unsized_Struct {
        sized_field_1: 3,
        unsized_field: [3],
    }; // generate an error if Unsized_Struct doesn't use generic optional sized

    let x = "simple string";
    print_fn(x);
    print_fn(&x);
}

// fn some_fn<T>(t: T) {}
// is equal to
// fn some_fn<T: Sized>(t: T) {} // this means by default a type parameter expects to have a sized param
fn some_fn<T: ?Sized>(t: &T) {} // this means by default a type parameter expects to have a sized param

fn print_fn<T: Debug + Sized>(t: T) {
    println!("{:?}", t)
}
