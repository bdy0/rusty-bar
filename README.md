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

## Dependencies
 - x11rb
 - chrono
 - toml

## License
This project is licensed under GPL3.
