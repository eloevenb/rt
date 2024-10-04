use rt::canvas::Canvas;
use rt::color::Color;

#[test]
fn test_canvas_creation() {
    let canvas = Canvas::new(10, 20);
    assert_eq!(canvas.width(), 10);
    assert_eq!(canvas.height(), 20);
}

#[test]
fn test_canvas_write_pixel() {
    let mut canvas = Canvas::new(10, 20);
    let red = Color::new(1.0, 0.0, 0.0);
    canvas.write_pixel(2, 3, red.to_u32());
    assert_eq!(canvas.get_pixel(2, 3), Some(&red.to_u32()));
}

