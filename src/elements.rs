use crate::config::Config;
use crate::window::is_crtc_valid;
use chrono::{DateTime, Local};
use x11rb::protocol::randr::ConnectionExt;
use x11rb::protocol::randr::GetScreenResourcesReply;
use x11rb::protocol::xproto::Char2b;
use x11rb::protocol::xproto::ConnectionExt as ProtoExt;

pub fn convert_to_char2(str: &str) -> Result<Vec<Char2b>, std::io::Error> {
    let str_char = str.chars();

    let mut str_char2b: Vec<Char2b> = Vec::new();

    for cur_char in str_char {
        let byte1 = ((cur_char as u32 >> 8) & 0xFF) as u8;
        let byte2 = (cur_char as u32 & 0xFF) as u8;

        str_char2b.push(Char2b { byte1, byte2 });
    }

    Ok(str_char2b)
}

pub fn draw_date_time(
    conn: &x11rb::rust_connection::RustConnection,
    config: &Config,
    screen_resources: &GetScreenResourcesReply,
    crtc_id: u32,
    id: u32,
    gc: u32,
    font: u32,
    font_height: i16,
) -> Result<(), Box<dyn std::error::Error>> {
    let date_time: DateTime<Local> = Local::now();

    let str = date_time.format(&config.time_format).to_string();

    if !is_crtc_valid(conn, crtc_id, screen_resources)? {
        return Ok(());
    }

    let cur_bar_width = &conn
        .randr_get_crtc_info(crtc_id, screen_resources.timestamp)?
        .reply()?
        .width;

    let width = conn
        .query_text_extents(font, &convert_to_char2(&str).unwrap())?
        .reply()?
        .overall_width as i16;

    let width = (*cur_bar_width as i16 - width) / 2;

    let height = config.bar_height as i16 - font_height / 2;

    conn.image_text8(id, gc, width, height, str.as_bytes())?;

    Ok(())
}
