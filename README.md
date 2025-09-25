# Terminal Chat

A simple terminal-based chat application written in Rust.

## Description

This application allows multiple clients to connect to a central server and exchange messages in real-time. The communication is done over TCP sockets.

## Features

*   Multi-client chat
*   Simple command-line interface

## Getting Started

### Prerequisites

*   [Rust](https://www.rust-lang.org/tools/install)

### Installation

1.  Clone the repository:
    ```sh
    git clone https://github.com/KodeCharya/Rust-chat-CLI.git
    ```
2.  Navigate to the project directory:
    ```sh
    cd chat-app
    ```

### Build

Build the application using cargo:

```sh
cargo build --release
```

### Usage

#### Server

To start the chat server, run the following command:

```sh
cargo run --release -- server [address]
```

*   `address` (optional): The IP address and port for the server to listen on. Defaults to `127.0.0.1:8080`.

Example:

```sh
cargo run --release -- server
```

#### Client

To connect to the chat server, run the following command in a new terminal:

```sh
cargo run --release -- client [address]
```

*   `address` (optional): The IP address and port of the server to connect to. Defaults to `127.0.0.1:8080`.

Example:

```sh
cargo run --release -- client
```

Now you can type messages in the client terminal and they will be broadcast to all other connected clients.
