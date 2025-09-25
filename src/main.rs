use std::io::Write;
use tokio::{
    io::{AsyncBufReadExt, AsyncWriteExt, BufReader},
    net::{TcpListener, TcpStream},
    sync::broadcast,
};

#[derive(Debug)]
struct Config {
    mode: String,
    address: String,
}

impl Config {
    fn new(args: &[String]) -> Result<Config, &'static str> {
        if args.len() < 2 {
            return Err("Not enough arguments. Usage: chat-app <server|client> [address]");
        }
        let mode = args[1].clone();
        let address = if args.len() > 2 {
            args[2].clone()
        } else {
            "127.0.0.1:8080".to_string()
        };

        Ok(Config { mode, address })
    }
}

#[tokio::main]
async fn main() {
    let args: Vec<String> = std::env::args().collect();
    let config = Config::new(&args).unwrap_or_else(|err| {
        eprintln!("Problem parsing arguments: {}", err);
        std::process::exit(1);
    });

    match config.mode.as_str() {
        "server" => {
            if let Err(e) = server(&config.address).await {
                eprintln!("Server error: {}", e);
            }
        }
        "client" => {
            if let Err(e) = client(&config.address).await {
                eprintln!("Client error: {}", e);
            }
        }
        _ => {
            eprintln!("Invalid mode. Use 'server' or 'client'.");
            std::process::exit(1);
        }
    }
}

async fn server(address: &str) -> Result<(), Box<dyn std::error::Error>> {
    let listener = TcpListener::bind(address).await?;
    println!("Server listening on {}", address);
    let (tx, _rx) = broadcast::channel(16);

    loop {
        tokio::select! {
            Ok((socket, addr)) = listener.accept() => {
                println!("New client connected: {}", addr);
                let tx = tx.clone();
                let mut rx = tx.subscribe();

                tokio::spawn(async move {
                    let (reader, mut writer) = socket.into_split();
                    let mut reader = BufReader::new(reader);
                    let mut line = String::new();

                    loop {
                        tokio::select! {
                            result = reader.read_line(&mut line) => {
                                match result {
                                    Ok(0) => break, // Connection closed
                                    Ok(_) => {
                                        // Broadcast the received message to other clients
                                        if let Err(e) = tx.send((line.clone(), addr)) {
                                            eprintln!("Failed to send message: {}", e);
                                        }
                                        line.clear();
                                    }
                                    Err(e) => {
                                        eprintln!("Failed to read from socket: {}", e);
                                        break;
                                    }
                                }
                            }
                            result = rx.recv() => {
                                if let Ok((msg, other_addr)) = result {
                                    if addr != other_addr {
                                        if let Err(e) = writer.write_all(msg.as_bytes()).await {
                                            eprintln!("Failed to write to socket: {}", e);
                                            break;
                                        }
                                    }
                                }
                            }
                        }
                    }
                    println!("Client disconnected: {}", addr);
                });
            }
            _ = tokio::signal::ctrl_c() => {
                println!("\nShutting down server.");
                break;
            }
        }
    }
    Ok(())
}

async fn client(address: &str) -> Result<(), Box<dyn std::error::Error>> {
    let stream = TcpStream::connect(address).await?;
    println!("Connected to server: {}", address);

    // Get username from user
    print!("Please enter your username: ");
    std::io::stdout().flush()?;
    let mut username = String::new();
    std::io::stdin().read_line(&mut username)?;
    let username = username.trim().to_string();

    let (reader, mut writer) = stream.into_split();
    let mut reader = BufReader::new(reader);
    let mut line = String::new();
    let mut stdout = tokio::io::stdout();

    let mut stdin_reader = BufReader::new(tokio::io::stdin());
    let mut stdin_line = String::new();

    println!("You can now start sending messages.");

    loop {
        tokio::select! {
            // Read messages from the server
            result = reader.read_line(&mut line) => {
                match result {
                    Ok(0) => {
                        println!("\nServer closed the connection.");
                        break;
                    }
                    Ok(_) => {
                        stdout.write_all(line.as_bytes()).await?;
                        line.clear();
                    }
                    Err(e) => {
                        eprintln!("\nFailed to read from server: {}", e);
                        break;
                    }
                }
            }
            // Read messages from stdin and send to the server
            result = stdin_reader.read_line(&mut stdin_line) => {
                 match result {
                    Ok(0) => break, // Stdin closed
                    Ok(_) => {
                        let message = format!("[{}]: {}", username, stdin_line);
                        if let Err(e) = writer.write_all(message.as_bytes()).await {
                            eprintln!("\nFailed to send message: {}", e);
                            break;
                        }
                        stdin_line.clear();
                    }
                    Err(e) => {
                        eprintln!("\nFailed to read from stdin: {}", e);
                        break;
                    }
                }
            }
            _ = tokio::signal::ctrl_c() => {
                println!("\nDisconnecting from server.");
                break;
            }
        }
    }
    Ok(())
}