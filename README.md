# Rusty bar
Rusty bar is a basic status bar for X11 written in Rust, that can be configured by a toml config file. As of now it only writes the current time, which can be formated to your liking.

## Features
 - time and date drawing
 - toml config file
 - bar position, size and color as well as the font size and color can be configured
 - multiple monitor support

## Missing features
 - TTF support
 - more bar widgets (cpuinfo, meminfo, tray, workspaces)

## Config
Config is saved in /home/{user}/.config/rusty_bar. It is generated automatically.

bar_position:
 - "Top"
 - "Bottom"

bar_color: (8 bit color)

monitor:
 - "Auto" (the default xrandr monitor)
 - "All" (all monitors)
 - monitor id (first number from xrandr --listmonitors)

font: (an X11 font)

font_color: (also 8bit color)

time_format: (see [format specifiers](https://docs.rs/chrono/latest/chrono/format/strftime/index.html))

## Dependencies
 - x11rb
 - chrono
 - toml

## License
This project is licensed under GPL3.
