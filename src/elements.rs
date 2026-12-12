use crate::config::Config;
use crate::window::Monitor;
use chrono::{DateTime, Local};
use x11rb::protocol::xproto::Char2b;
use x11rb::protocol::xproto::ConnectionExt as ProtoExt;
use x11rb::protocol::xproto::QueryFontReply;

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
    monitor: &Monitor,
    gc: u32,
    font: u32,
    font_info: &QueryFontReply,
) -> Result<(), Box<dyn std::error::Error>> {
    let date_time: DateTime<Local> = Local::now();

    let str = date_time.format(&config.time_format).to_string();

    let width = conn
        .query_text_extents(font, &convert_to_char2(&str).unwrap())?
        .reply()?
        .overall_width as i16;

    let x = (monitor.width as i16 - width) / 2;

    let y = (config.bar_height as i16 + font_info.font_ascent - font_info.font_descent) / 2;

    conn.image_text8(monitor.bar_id, gc, x, y, str.as_bytes())?;

    println!("Drawn date_time successfully!");
    Ok(())
}
