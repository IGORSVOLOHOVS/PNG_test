// parser.rs
use image::GenericImageView;

pub struct Parser{
    img: image::DynamicImage,
    width: u32,
    height: u32,
    darkness_threshold: u8,
}

impl Parser{
    pub fn new(path: &str) -> Parser {
        // Загрузите изображение из файла
        let img = image::open(path)
            .expect("Не удалось загрузить изображение");

        Parser::from_image(img)
    }

    pub fn from_image(img: image::DynamicImage) -> Parser {
        // Получите размер изображения
        let (width, height) = img.dimensions();

        // darkness_threshold
        let darkness_threshold: u8 = 0;

        Parser{
            img,
            width,
            height,
            darkness_threshold,
        }
    }

    pub fn set_darkness_threshold(mut self, threshold: u8) -> Self {
        self.darkness_threshold = threshold;
        self
    }

    pub fn create_field(&self) -> Vec<u8> {
        // Создайте вектор для хранения 0 и 1
        let mut pixels_u1: Vec<u8> = Vec::with_capacity((self.width * self.height) as usize);

        // Заполните вектор значениями пикселей изображения 0 или 1 в зависимости от того, является ли пиксель черным
        for y in 0..self.height {
            for x in 0..self.width {
                pixels_u1.push(self.is_pixel_black(self.img.get_pixel(x, y)) as u8);
            }
        }
        pixels_u1
    }

    fn is_pixel_black(&self, pixel: image::Rgba<u8>) -> bool {
        // Вычисляем среднюю интенсивность цветовых компонент (R, G, B)
        let intensity = (pixel[0] as u16 + pixel[1] as u16 + pixel[2] as u16) / 3;

        // Проверяем, является ли интенсивность меньше заданного порога черноты
        return intensity <= (self.darkness_threshold as u16);
    }
}

#[cfg(test)]
mod tests {
    use super::Parser;

    #[test]
    fn counts_black_pixels_in_generated_image() {
        // Синтетическая картинка 3x2: два чёрных, один тёмно-серый, три светлых пикселя
        let img = image::RgbImage::from_fn(3, 2, |x, y| match (x, y) {
            (0, 0) | (2, 1) => image::Rgb([0, 0, 0]),
            (1, 0) => image::Rgb([40, 40, 40]),
            _ => image::Rgb([255, 255, 255]),
        });
        let parser = Parser::from_image(image::DynamicImage::ImageRgb8(img));

        let field = parser.set_darkness_threshold(42).create_field();
        assert_eq!(field, vec![1, 1, 0, 0, 0, 1]);

        let img = image::RgbImage::from_pixel(2, 2, image::Rgb([40, 40, 40]));
        let field = Parser::from_image(image::DynamicImage::ImageRgb8(img))
            .set_darkness_threshold(10)
            .create_field();
        assert_eq!(field.iter().filter(|p| **p == 1).count(), 0);
    }
}
