use config::load_config;
use elements::draw_date_time;
use window::{Monitor, create_bar, is_crtc_valid};
use x11rb::connection::Connection;
use x11rb::protocol::Event;
use x11rb::protocol::randr::ConnectionExt as _;
use x11rb::protocol::xproto::*;

mod config;
mod elements;
mod window;

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let (conn, screen_num) = x11rb::connect(None)?;
    let screen = &conn.setup().roots[screen_num];

    let config = load_config()?;

    let win_aux = CreateWindowAux::new()
        .background_pixel(screen.black_pixel)
        .event_mask(EventMask::EXPOSURE);

    //let mut win_id: Vec<u32> = Vec::new();
    let mut monitors: Vec<Monitor> = Vec::new();

    let screen_resources = &conn.randr_get_screen_resources(screen.root)?.reply()?;

    if config.monitor != -1 {
        let cur_crtc_id = screen_resources.crtcs[config.monitor as usize];

        let crtc_info = &conn
            .randr_get_crtc_info(cur_crtc_id, screen_resources.timestamp)?
            .reply()?;

        let cur_bar_id = create_bar(&conn, screen.root, crtc_info, &config, &win_aux)?;

        monitors.push(Monitor {
            bar_id: cur_bar_id,
            crtc_id: cur_crtc_id,
            time_id: 0,
        });
    } else {
        //all monitors
        for monitor in 0..screen_resources.crtcs.len() {
            /*let crtc_info = &conn
                .randr_get_crtc_info(screen_resources.crtcs[monitor], screen_resources.timestamp)?
                .reply()?;

            if !is_crtc_valid(&conn, screen_resources.crtcs[monitor], screen_resources)? {
                continue;
            }

            win_id.push(create_bar(
                &conn,
                screen.root,
                crtc_info,
                &config,
                &win_aux,
            )?);*/
            let cur_crtc_id = screen_resources.crtcs[monitor];

            if !is_crtc_valid(&conn, cur_crtc_id, screen_resources)? {
                continue;
            }

            let crtc_info = &conn
                .randr_get_crtc_info(cur_crtc_id, screen_resources.timestamp)?
                .reply()?;

            let cur_bar_id = create_bar(&conn, screen.root, crtc_info, &config, &win_aux)?;

            monitors.push(Monitor {
                bar_id: cur_bar_id,
                crtc_id: cur_crtc_id,
                time_id: 0,
            });
        }
    }

    let font = conn.generate_id()?;

    conn.open_font(font, config.font.as_bytes())?;

    let font_height = conn.query_font(font)?.reply()?;
    let font_height = font_height.font_ascent + font_height.font_descent;

    let gc = conn.generate_id()?;
    let values = CreateGCAux::default()
        .foreground(screen.white_pixel)
        .background(screen.black_pixel)
        .font(font);

    conn.create_gc(gc, screen.root, &values)?;

    //conn.close_font(font)?;

    conn.flush()?;

    loop {
        let event = conn.wait_for_event()?;
        println!("Event: {:?}", event);

        match event {
            Event::Expose(_) => {
                //conn.image_text8(*id, gc, 10, 10, text.as_bytes())?;
                for monitor in 0..monitors.len() {
                    draw_date_time(
                        &conn,
                        &config,
                        screen_resources,
                        monitors[monitor].crtc_id,
                        monitors[monitor].bar_id,
                        gc,
                        font,
                        font_height,
                    )?;
                    println!("drawn");
                }
                conn.flush()?;
            }
            _ => {}
        }
    }
    //Ok(())
}
