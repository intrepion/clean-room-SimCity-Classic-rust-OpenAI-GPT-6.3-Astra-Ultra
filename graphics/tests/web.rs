#![cfg(all(target_arch = "wasm32", feature = "web"))]

pub async fn web_frame(
    element: web_sys::HtmlCanvasElement,
    city: &ebbstreet_engine::City,
) -> Result<(), String> {
    ebbstreet_graphics::Canvas::new(element)
        .await?
        .draw(city, 0.)
}

pub async fn town_frame(
    element: web_sys::HtmlCanvasElement,
    town: &ebbstreet_engine::sandbox::Town,
) -> Result<(), String> {
    ebbstreet_graphics::Canvas::new(element)
        .await?
        .draw_town(town, 52, 57, 24, 0.)
}
