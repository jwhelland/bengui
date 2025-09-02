# Bengui

An application built with the [Bevy game engine](https://bevyengine.org/).

An experiement of running the ECS engine headless with bevy_remote and a separate UI that 
displays what is happening in the engine.

## Workspace Structure

This project is a Cargo workspace that consists of two crates:

*   `engine`: The core logic of the application.
*   `ui`: The user interface of the application.

## Getting Started

To get started, you will need to have [Rust](https://www.rust-lang.org/tools/install) installed.

1.  **Clone the repository:**

    ```bash
    git clone <repository-url>
    cd bengui
    ```

2.  **Build the project:**

    ```bash
    cargo build
    ```

3.  **Run the application:**

    ```bash
    cargo run -p engine 
    cargo run -p ui
    ```

