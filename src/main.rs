mod parser;

use parser::Parser;

fn main() {
    // Путь к картинке берём из первого аргумента командной строки (по умолчанию example.png)
    let path = std::env::args().nth(1).unwrap_or_else(|| String::from("example.png"));

    // Загрузите изображение из файла, устанавливаем порог черноты 
    // и создаем поле из 0 и 1
    let pixels = 
        Parser::new(&path)
        .set_darkness_threshold(42)
        .create_field();

    // Теперь у вас есть вектор pixels, содержащий 1 для черных пикселей и 0 для остальных.
    let mut counter = 0;
    pixels.iter().for_each(|pix| if *pix == 1 {counter+=1; });

    println!("{} pixels are black", counter);
}
