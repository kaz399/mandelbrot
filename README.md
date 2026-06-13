# Mandelbrot

Self-study program for drawing the Mandelbrot set.

This code based on the "[pixels](https://github.com/parasyte/pixels)" sample code.

<img src="image/IMG-2021-06-22-18-36-07.png" width="320">
<img src="image/IMG-2021-06-22-18-37-06.png" width="320">

## Multi Platform

This program works on multi platforms. (Windows, MacOS, Linux)

## Run

```
cargo run --release
```


## Operation

### Mouse only

| Operation | Action |
|-----------|--------|
| Left click | Center view on clicked point |
| Left double-click | Zoom in at clicked point |
| Left drag | Pan |
| Shift + left drag | Pan locked to horizontal or vertical axis |
| Shift + left click | Zoom in at clicked point |
| Right click | Zoom out at cursor |
| Middle click | Reset view |
| Scroll up / down | Zoom in / out at cursor |
| Ctrl + scroll | Fine zoom at cursor |

### Keyboard only

| Key | Action |
|-----|--------|
| <kbd>H</kbd> / <kbd>J</kbd> / <kbd>K</kbd> / <kbd>L</kbd> or arrow keys | Pan |
| <kbd>=</kbd> / <kbd>+</kbd> | Zoom in |
| <kbd>-</kbd> | Zoom out |
| <kbd>Shift</kbd><kbd>=</kbd> / <kbd>Shift</kbd><kbd>-</kbd> | Fine zoom in / out |
| <kbd>A</kbd> | Toggle auto zoom |
| <kbd>Escape</kbd> | Stop auto zoom |
| <kbd>Space</kbd> | Reset view |
| <kbd>I</kbd> | Toggle information display |
| <kbd>Q</kbd> | Quit |

## Documents

* [OPTIMIZATION.md](OPTIMIZATION.md) ([Japanese](OPTIMIZATION_ja.md)) : rendering performance optimization notes

## History

June 13, 2026: Improve performance (see [OPTIMIZATION.md](OPTIMIZATION.md))  
June 25, 2021: Support auto zoom function  
June 24, 2021: Support keyboard control and information display  
June 23, 2021: Improve performance  
June 22, 2021: 1st Release  
