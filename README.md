<div align="center">

# Chip8 Muemulator
</br><img src="https://upload.wikimedia.org/wikipedia/commons/9/9e/PONG_CHIP8.png" alt="A picture of how a Chip8 game looks like. Or you could've just ran my program :p" width="500">
</br>A rudimentary implementation of the Chip8 system in Rust.
</div>

## Why did you do that?
I want to get into building emulators and this is widely considered <i>-the-</i> beginner project.
## Got any games?
Chip8 is kinda like an uber basic Atari console. Included with the project is a version of Pong, but other downloaded games are playable if placed in the "game" folder. (Remember to also remove Pong from the game folder if you do this!!!)
## Oh god my ears
Yeahhhh... the sound implementation is kinda primitive in this emulator. In the future I intend on using crates like Rodio to simulate sound chips, but I figured that this is probably good enough for the Chip8's singular buzzer. My bad.
## How do I run this thing?
The emulator is written in Rust (it was either that or C++ 💀). To run it, first compile it with the following command:

```
cargo build
```
Then to run the compiled binary on Linux, run the following command:

```
WINIT_UNIX_BACKEND=x11 ./target/debug/chip8
```
After that, enjoy! You have to. It's required.
## Documentation used
- [Cowgod's Chip-8 Technical Reference](http://devernay.free.fr/hacks/chip8/C8TECH10.HTM)
- [Chip-8 Design Specification](https://www.cs.columbia.edu/~sedwards/classes/2016/4840-spring/designs/Chip8.pdf)
