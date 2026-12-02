// fn main() {
//     let width1 = 30;
//     let height1 = 50;

//     println!(
//         "The area of the rectangle is {} square pixels",
//         area(width1, height1)
//     )
// }

// fn area(width: u32, height: u32) -> u32 {
//     width * height
// }



// USING TUPLES

// fn main() {
//     let react1 = (30,50);

//     println!(
//         "The area of the rectangle is {} square pixels",
//            area(react1)
//     )
// }

// fn area(dimensions: (u32, u32)) -> u32 {
//     dimensions.0 * dimensions.1
// }


// USING STRUCTS

// struct Rectangle {
//     width: u32,
//     height: u32,
// }
// fn main() {
//     let rect1 = Rectangle{
//         width: 30,
//         height: 50
//     };

//     println!(
//         "The area of the rectangle is {} square pixels",
//         area(&rect1)
//     )
// }

// fn area(rectangle: &Rectangle) -> u32{
//     rectangle.width * rectangle.height
// }

// Using METHODS

#[derive(Debug)]
struct Rectangle{
    width: u32,
    height: u32,
}

impl Rectangle {
    fn area(&self) -> u32{
        self.width * self.height
    }

    fn width(&self) -> u32{
       if self.width > 0 {
           self.width
       } else {
           0
       }
    }
}

fn main() {
    let rect1 = Rectangle{
        width: 30,
        height: 50
    };

    println!("The area of the rectangle is {} square pixels, with a width of {}", rect1.area(), rect1.width());
}