use config::load_config;
use window::create_bar;
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::*;

mod config;
mod window;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen_num) = x11rb::connect(None)?;
    let screen = &conn.setup().roots[screen_num];

    let config = load_config()?;

    let win_aux = CreateWindowAux::new()
        .background_pixel(screen.black_pixel)
        .event_mask(EventMask::EXPOSURE);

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

    let font = conn.generate_id()?;

    let text = "Hello world";

    conn.open_font(font, config.font.as_bytes())?;

    let gc = conn.generate_id()?;
    let values = CreateGCAux::default()
        .foreground(screen.white_pixel)
        .background(screen.black_pixel)
        .font(font);

    conn.create_gc(gc, screen.root, &values)?;

    conn.close_font(font)?;

    conn.flush()?;

    loop {
        let event = conn.wait_for_event()?;
        println!("Event: {:?}", event);

        match event {
            Event::Expose(_) => {
                conn.image_text8(win_id[0], gc, 10, 10, text.as_bytes())?;
                conn.flush()?;
            }
            _ => {}
        }
    }
    //Ok(())
}
