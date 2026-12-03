use x11rb::COPY_DEPTH_FROM_PARENT;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::*;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen_num) = x11rb::connect(None)?;
    let screen = &conn.setup().roots[screen_num];

    let win_id = conn.generate_id()?;
    let win_aux = CreateWindowAux::new().background_pixel(screen.white_pixel);

    let screen_resources = &conn.randr_get_screen_resources(screen.root)?.reply()?;
    let crtc_info = &conn
        .randr_get_crtc_info(screen_resources.crtcs[0], screen_resources.timestamp)?
        .reply()?;

    conn.create_window(
        COPY_DEPTH_FROM_PARENT,
        win_id,
        screen.root,
        0,
        0,
        crtc_info.width,
        120,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &win_aux,
    )?;

    conn.map_window(win_id)?;
    conn.flush()?;

    loop {
        println!("Event: {:?}", conn.wait_for_event()?);
    }

    //Ok(())
}
