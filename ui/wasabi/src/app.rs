use crate::alloc::string::ToString;
use alloc::format;
use alloc::rc::Rc;
use alloc::string::String;
use core::cell::RefCell;
use net_wasabi::http::HttpClient;
use noli::error::Error as OsError;
use noli::error::Result as OsResult;
use noli::prelude::SystemApi;
use noli::println;
use noli::sys::api::MouseEvent;
use noli::sys::wasabi::Api;
use noli::window::{StringSize, Window};
use saba_core::browser::Browser;
use saba_core::constants::*;
use saba_core::display_item::DisplayItem;
use saba_core::error::Error;
use saba_core::http::HttpResponse;
use saba_core::renderer::layout::computed_style::{FontSize, TextDecoration};
use saba_core::renderer::layout::layout_object::LayoutPoint;
use saba_core::url::Url;

const SAMPLE_HTML: &str = r#"<html><head><style>
  h1 { background-color: lightgray; }
  .note { background-color: orange; color: navy; }
</style></head><body>
  <h1>saba</h1>
  <p>Hello, WasabiOS!</p>
  <p class="note">Second block sibling, painted below the first.</p>
</body></html>"#;

static CONTENT_ORIGIN_X: i64 = WINDOW_PADDING;
static CONTENT_ORIGIN_Y: i64 = TOOLBAR_HEIGHT + WINDOW_PADDING;

#[derive(Debug)]
pub struct WasabiUI {
    browser: Rc<RefCell<Browser>>,
    window: Window,
    input_url: String,
}

impl WasabiUI {
    pub fn new(browser: Rc<RefCell<Browser>>) -> Self {
        Self {
            browser,
            window: Window::new(
                "saba".to_string(),
                WHITE,
                WINDOW_INIT_X_POS,
                WINDOW_INIT_Y_POS,
                WINDOW_WIDTH,
                WINDOW_HEIGHT,
            )
            .unwrap(),
            input_url: String::new(),
        }
    }

    pub fn start(&mut self) -> Result<(), Error> {
        self.setup()?;

        self.run_app()?;

        Ok(())
    }

    fn run_app(&mut self) -> Result<(), Error> {
        loop {
            self.handle_key_input()?;
            self.handle_mouse_input()?;
        }
    }

    fn setup(&mut self) -> Result<(), Error> {
        if let Err(error) = self.setup_toolbar() {
            return Err(Error::InvalidUI(format!(
                "failed to initialize a toolbar with error: {:#?}",
                error
            )));
        }
        self.update_address_bar()?;
        self.render_page(SAMPLE_HTML)?;
        self.window.flush();
        Ok(())
    }

    fn setup_toolbar(&mut self) -> OsResult<()> {
        self.window
            .fill_rect(LIGHT_GRAY, 0, 0, WINDOW_WIDTH, TOOLBAR_HEIGHT)?;

        self.window
            .draw_line(GRAY, 0, TOOLBAR_HEIGHT, WINDOW_WIDTH - 1, TOOLBAR_HEIGHT)?;
        self.window.draw_line(
            DARK_GRAY,
            0,
            TOOLBAR_HEIGHT + 1,
            WINDOW_WIDTH - 1,
            TOOLBAR_HEIGHT + 1,
        )?;

        self.window
            .draw_string(BLACK, 5, 5, "Address:", StringSize::Medium, false)?;

        self.window
            .fill_rect(WHITE, 70, 2, WINDOW_WIDTH - 74, 2 + ADDRESS_BAR_HEIGHT)?;

        self.window.draw_line(GRAY, 70, 2, WINDOW_WIDTH - 4, 2)?;
        self.window
            .draw_line(GRAY, 70, 2, 70, 2 + ADDRESS_BAR_HEIGHT)?;
        self.window.draw_line(BLACK, 71, 3, WINDOW_WIDTH - 5, 3)?;
        self.window
            .draw_line(GRAY, 71, 3, 71, 1 + ADDRESS_BAR_HEIGHT)?;

        Ok(())
    }

    fn handle_key_input(&mut self) -> Result<(), Error> {
        let Some(key) = Api::read_key() else {
            return Ok(());
        };

        match key {
            '\n' | '\r' => self.navigate()?,
            // '\x08' (BS) and '\u{7f}' (DEL) both mean backspace on different terminals.
            '\x08' | '\u{7f}' => {
                self.input_url.pop();
                self.update_address_bar()?;
            }
            c if c.is_ascii_graphic() || c == ' ' => {
                self.input_url.push(c);
                self.update_address_bar()?;
            }
            _ => {}
        }

        Ok(())
    }

    fn handle_mouse_input(&mut self) -> Result<(), Error> {
        let _mouse: Option<MouseEvent> = Api::get_mouse_cursor_info();
        Ok(())
    }

    fn update_address_bar(&mut self) -> Result<(), Error> {
        self.window
            .fill_rect(WHITE, 70, 2, WINDOW_WIDTH - 74, 2 + ADDRESS_BAR_HEIGHT)
            .map_err(|e| ui_error("update address bar", e))?;

        let max_chars = ((WINDOW_WIDTH - 80) / CHAR_WIDTH) as usize;
        let visible = if self.input_url.len() > max_chars {
            &self.input_url[..max_chars]
        } else {
            &self.input_url
        };

        self.window
            .draw_string(BLACK, 74, 6, visible, StringSize::Medium, false)
            .map_err(|e| ui_error("draw address bar text", e))?;

        self.window.flush();
        Ok(())
    }

    fn navigate(&mut self) -> Result<(), Error> {
        let url_text = normalize_input_url(&self.input_url);
        if url_text.is_empty() {
            return self.show_error("Enter a URL.");
        }
        if url_text.starts_with("https://") {
            return self.show_error("HTTPS is not supported. Use http://");
        }

        self.input_url = url_text.clone();
        self.update_address_bar()?;

        let parsed = match Url::new(url_text).parse() {
            Ok(url) => url,
            Err(e) => return self.show_error(&e),
        };

        let port = match parsed.port().parse::<u16>() {
            Ok(port) => port,
            Err(e) => return self.show_error(&format!("Invalid port: {}", e)),
        };

        let path = if parsed.searchpart().is_empty() {
            parsed.path()
        } else {
            format!("{}?{}", parsed.path(), parsed.searchpart())
        };

        let response = match HttpClient::new().get(parsed.host(), port, path) {
            Ok(response) => response,
            Err(e) => return self.show_error(&format!("{:?}", e)),
        };

        self.apply_response(response)?;
        self.update_address_bar()?;
        self.window.flush();
        Ok(())
    }

    fn show_error(&mut self, message: &str) -> Result<(), Error> {
        println!("{}", message);
        let safe = message.replace('<', "").replace('>', "");
        let html = format!(
            "<html><head></head><body><h1>Error</h1><p>{}</p></body></html>",
            safe
        );
        self.render_page(&html)?;
        self.update_address_bar()?;
        self.window.flush();
        Ok(())
    }

    fn render_page(&mut self, html: &str) -> Result<(), Error> {
        let raw = format!("HTTP/1.1 200 OK\nContent-Type: text/html\n\n{}", html);
        let response = HttpResponse::new(raw)?;
        self.apply_response(response)
    }

    fn apply_response(&mut self, response: HttpResponse) -> Result<(), Error> {
        {
            let page = self.browser.borrow().current_page();
            page.borrow_mut().receive_response(response);
        }

        self.paint_content()
    }

    fn paint_content(&mut self) -> Result<(), Error> {
        self.window
            .fill_rect(
                WHITE,
                CONTENT_ORIGIN_X,
                CONTENT_ORIGIN_Y,
                CONTENT_AREA_WIDTH,
                CONTENT_AREA_HEIGHT,
            )
            .map_err(|e| ui_error("clear content area", e))?;

        let items: alloc::vec::Vec<DisplayItem> =
            self.browser.borrow().current_page().borrow().display_items();

        for item in &items {
            self.paint_display_item(item)?;
        }

        self.window.flush();
        Ok(())
    }

    fn paint_display_item(&mut self, item: &DisplayItem) -> Result<(), Error> {
        match item {
            DisplayItem::Rect {
                style,
                layout_point,
                layout_size,
            } => {
                let (x, y) = to_screen(layout_point);
                let Some((x, y, w, h)) =
                    clip_rect(x, y, layout_size.width(), layout_size.height())
                else {
                    return Ok(());
                };

                self.window
                    .fill_rect(style.background_color().code_u32(), x, y, w, h)
                    .map_err(|e| ui_error("fill_rect", e))?;
            }

            DisplayItem::Text {
                text,
                style,
                layout_point,
            } => {
                if text.is_empty() {
                    return Ok(());
                }

                let (x, y) = to_screen(layout_point);
                if !is_visible_origin(x, y) {
                    return Ok(());
                }

                self.window
                    .draw_string(
                        style.color().code_u32(),
                        x,
                        y,
                        text,
                        string_size(&style.font_size()),
                        style.text_decoration() == TextDecoration::Underline,
                    )
                    .map_err(|e| ui_error("draw_string", e))?;
            }
        }

        Ok(())
    }
}

fn normalize_input_url(raw: &str) -> String {
    let trimmed = raw.trim();
    if trimmed.is_empty() {
        return String::new();
    }
    if trimmed.starts_with("http://") || trimmed.starts_with("https://") {
        return trimmed.to_string();
    }
    format!("http://{}", trimmed)
}

fn to_screen(p: &LayoutPoint) -> (i64, i64) {
    (p.x() + CONTENT_ORIGIN_X, p.y() + CONTENT_ORIGIN_Y)
}

fn clip_rect(x: i64, y: i64, w: i64, h: i64) -> Option<(i64, i64, i64, i64)> {
    let left = x.max(CONTENT_ORIGIN_X);
    let top = y.max(CONTENT_ORIGIN_Y);
    let right = (x + w).min(CONTENT_ORIGIN_X + CONTENT_AREA_WIDTH);
    let bottom = (y + h).min(CONTENT_ORIGIN_Y + CONTENT_AREA_HEIGHT);

    if right <= left || bottom <= top {
        return None;
    }
    Some((left, top, right - left, bottom - top))
}

fn is_visible_origin(x: i64, y: i64) -> bool {
    x >= CONTENT_ORIGIN_X
        && x < CONTENT_ORIGIN_X + CONTENT_AREA_WIDTH
        && y >= CONTENT_ORIGIN_Y
        && y < CONTENT_ORIGIN_Y + CONTENT_AREA_HEIGHT
}

fn string_size(font_size: &FontSize) -> StringSize {
    match font_size {
        FontSize::Medium => StringSize::Medium,
        // FontSize::XLarge is 2x glyphs; StringSize::XLarge is 3x — different scales.
        FontSize::XLarge => StringSize::Large,
        FontSize::XXLarge => StringSize::XLarge,
    }
}

fn ui_error(context: &str, e: OsError) -> Error {
    Error::InvalidUI(format!("{} failed: {:#?}", context, e))
}
