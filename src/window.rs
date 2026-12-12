use crate::config::{BarPosition, Config};
use x11rb::COPY_DEPTH_FROM_PARENT;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as RandrConn;
use x11rb::protocol::randr::GetCrtcInfoReply;
use x11rb::protocol::randr::GetScreenResourcesReply;
use x11rb::protocol::xproto::*;
use x11rb::wrapper::ConnectionExt as _;

pub struct Monitor {
    pub bar_id: u32,
    pub crtc_id: u32,
    pub width: u16,
    pub height: u16,
}

pub fn is_crtc_valid(
    conn: &x11rb::rust_connection::RustConnection,
    id: u32,
    screen_resources: &GetScreenResourcesReply,
) -> Result<bool, Box<dyn std::error::Error>> {
    let crtc_info = &conn
        .randr_get_crtc_info(id, screen_resources.timestamp)?
        .reply()?;

    if crtc_info.width != 0
        && crtc_info.height != 0
        && !crtc_info.outputs.is_empty()
        && crtc_info.mode != 0
    {
        Ok(true)
    } else {
        Ok(false)
    }
}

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
