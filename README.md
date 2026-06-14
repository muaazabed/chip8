<div align="center">
<h1>Chip8 Muemulator</h1>
</br><img src="https://upload.wikimedia.org/wikipedia/commons/9/9e/PONG_CHIP8.png" alt="A picture of how a Chip8 game looks like. Or you could've just ran my program :p" width="500">
</br>A rudimentary implementation of the Chip8 system in Rust.
</div>
<h2>Why did you do that?</h2>
I wanted to get into building emulators and this is generally considered as <i>-the-</i> beginner project.
<h2>Got any games?</h2>
Chip8 is kinda like an uber basic Atari console. Included with the project is a version of Pong, but other downloaded games are playable if placed in the "game" folder. (Remember to also remove Pong from the game folder if you do this!!!)
<h2>Oh god my ears</h2>
Yeahhhh... the sound implementation is kinda primitive in this emulator. In the future I intend on using crates like Rodio to simulate sound chips, but I figured that this is probably good enough for the Chip8's singular buzzer. My bad.
<h2>How do I run this thing?</h2>
The emulator is written in Rust (it was either that or C++ 💀). To run it, first compile it with the following command:

```
cargo build
```
Then to run the compiled binary on Linux, run the following command:

```
WINIT_UNIX_BACKEND=x11 ./target/debug/chip8
```
After that, enjoy! You have to. It's required.
