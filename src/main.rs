use std::io;
use image::ImageFormat;
fn convert(output_format:&str){
        let input = "h.png";
    let output = format!("y{}",output_format);

    let img = image::open(input).expect("ba");
    
    let format=match output_format{
        ".png"=> ImageFormat::Png,
        ".jpeg"=>ImageFormat::Jpeg,
        ".webp"=>ImageFormat::WebP,
        _ => {
        println!("Unsupported format");
        return;
    }
    };
    img.save_with_format(&output, format).expect("Failed to save image");
}
fn main() {
    let mut option =String::new();
    let mut input = String::new();
    println!("enter the file to convert");
    io::stdin().read_line(&mut input).expect("Failed to read");


    loop{
        option.clear();

    println!("which fromat\n
              1.png \n
              2.jpeg \n
              3. webp"
              );
    io::stdin().read_line(&mut option).expect("failed to read");

    let choice: i32 = match option.trim().parse() {
            Ok(n) => n,
            Err(_) => {
                println!("Invalid input");
                continue;
            }
        };
    match choice {
        1 => convert(".png"),
        2 => convert(".jpeg"),
        3 => convert(".webp"),
        0 => break,
        _ => println!("Invalid option"),
       
    }
    }

}
