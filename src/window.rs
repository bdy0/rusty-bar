use crate::config::{BarPosition, Config};
use x11rb::COPY_DEPTH_FROM_PARENT;
use x11rb::connection::Connection;
use x11rb::protocol::randr::GetCrtcInfoReply;
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

pub fn create_bar(
    conn: &x11rb::rust_connection::RustConnection,
    root: Window,
    crtc_info: &GetCrtcInfoReply,
    config: &Config,
    win_aux: &CreateWindowAux,
) -> Result<u32, Box<dyn std::error::Error>> {
    let win_id = conn.generate_id()?;

    let mut y: i16 = crtc_info.y;

    if config.bar_pos == BarPosition::Bottom {
        y = crtc_info.height as i16 - y;
    }

    conn.create_window(
        COPY_DEPTH_FROM_PARENT,
        win_id,
        root,
        crtc_info.x,
        y,
        crtc_info.width,
        config.bar_height,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        win_aux,
    )?;

    conn.change_property32(
        PropMode::REPLACE,
        win_id,
        intern_atom(&conn, true, b"_NET_WM_WINDOW_TYPE")?
            .reply()?
            .atom,
        AtomEnum::ATOM,
        &[intern_atom(&conn, true, b"_NET_WM_WINDOW_TYPE_DOCK")?
            .reply()?
            .atom],
    )?;

    conn.map_window(win_id)?;

    Ok(win_id)
}
