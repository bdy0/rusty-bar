use config::load_config;
use window::create_bar;
use x11rb::connection::Connection;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::*;

mod config;
mod window;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen_num) = x11rb::connect(None)?;
    let screen = &conn.setup().roots[screen_num];

    let config = load_config()?;

    let win_aux = CreateWindowAux::new().background_pixel(screen.black_pixel);

    let mut win_id: Vec<u32> = Vec::new();

    let screen_resources = &conn.randr_get_screen_resources(screen.root)?.reply()?;

    if config.monitor != -1 {
        let crtc_info = &conn
            .randr_get_crtc_info(
                screen_resources.crtcs[config.monitor as usize],
                screen_resources.timestamp,
            )?
            .reply()?;

        win_id.push(create_bar(
            &conn,
            screen.root,
            crtc_info,
            &config,
            &win_aux,
        )?);
    } else {
        //all monitors
        for monitor in 0..screen_resources.crtcs.len() {
            let crtc_info = &conn
                .randr_get_crtc_info(screen_resources.crtcs[monitor], screen_resources.timestamp)?
                .reply()?;

            if crtc_info.width == 0 && crtc_info.height == 0 {
                continue;
            }

            win_id.push(create_bar(
                &conn,
                screen.root,
                crtc_info,
                &config,
                &win_aux,
            )?);
        }
    }

    /*let win_id = conn.generate_id()?;

    conn.create_window(
        COPY_DEPTH_FROM_PARENT,
        win_id,
        screen.root,
        crtc_info.x,
        crtc_info.y,
        crtc_info.width,
        config.bar_height,
        0,
        WindowClass::INPUT_OUTPUT,
        0,
        &win_aux,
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

    conn.map_window(win_id)?;*/
    conn.flush()?;

    loop {
        println!("Event: {:?}", conn.wait_for_event()?);
    }

    //Ok(())
}
