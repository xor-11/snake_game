# Snake Game (Bevy 0.18)

A highly polished, data-driven implementation of the classic arcade game Snake, built with Rust and the [Bevy](https://bevyengine.org/) Entity Component System (ECS) engine.

## 🚀 Features

* **Strict ECS Architecture:** Pure data-oriented design. Game logic is strictly decoupled into distinct Systems, Components, Events, and Resources.
* **Responsive Window Scaling:** The game board, grid, and UI elements mathematically scale in real-time to fit any window size while maintaining a strict square aspect ratio.
* **Deterministic Memory Safety:** Tail growth and movement are handled via an ordered vector of Entity IDs, preventing memory overlaps and ensuring `O(N)` performance during food spawning.
* **State Management:** Utilizes Bevy's built-in `States` to cleanly pause the execution loop upon death and handle restart mechanics.
* **Aesthetics:** Features a dynamic two-tone background checkerboard and scalable minimalist typography.

## 🛠️ Project Structure

The codebase is highly modular, avoiding the "everything in `main.rs`" anti-pattern:
* `systems/` - Isolated execution logic (`movement.rs`, `spawner.rs`, `collision.rs`, `grid.rs`, `food.rs`, `ui.rs`).
* `components.rs` - Plain data tags (e.g., `Position`, `SnakeHead`).
* `resources.rs` - Global singletons (e.g., `Score`, `SnakeTimer`).
* `events.rs` - Decoupled message bus signals (e.g., `GrowthEvent`).
* `game_state.rs` - The `GameState` enum.

## 🎮 Controls

* **Movement:** `Up`, `Down`, `Left`, `Right` Arrow Keys.
* **Restart:** `Spacebar` (Only active during the Game Over state).

## 💻 Installation & Running

Ensure you have the latest version of [Rust and Cargo installed](https://rustup.rs/). 

Clone the repository and run the game with release optimizations for maximum performance:

```bash
git clone [https://github.com/xor-11/modern_snake.git](https://github.com/xor-11/snake_game.git)
cd snake_game
cargo run --releases