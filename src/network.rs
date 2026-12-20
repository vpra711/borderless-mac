// network related
use crate::{
    hashing::Hasher,
    logger::*,
    mouse::handle_mouse_data,
    keyboard::handle_keyboard_data,
    package::*,
    THREADPOOL,
    SYSTEM_CONFIG,
    APP_CONFIG
};
use std::sync::mpsc::{
    Receiver, Sender, channel
};
use std::io::{
    Read, Write
};
use std::net::{
    TcpListener,
    TcpStream,
    Shutdown
};
use std::time::Duration;

pub fn start_server() {

}

pub fn new_client_thread() {

}

pub fn start_service() {
    let (sender, receiver) = channel::<TcpStream>();
    start_listening(sender);
    handle_connection(receiver);
}

pub fn start_listening(sender: Sender::<TcpStream>) {
    let message_listener = TcpListener::bind("[::]:15101");
    let clipboard_listener = TcpListener::bind("[::]:15100");

    let sender_clone = sender.clone();
    THREADPOOL.execute(move || {
        let Ok(message_streams) = message_listener else {
            Log::error("unable to bind to message port: 15101");
            return
        };
        Log::info("listening on port: 15101");
        for stream in message_streams.incoming() {
            let Ok(stream) = stream else {
                Log::error("error: new tcp incomming message connction rejected");
                return
            };
            sender_clone.send(stream);
        }
    });

    THREADPOOL.execute(move || {
        let Ok(clipboard_streams) = clipboard_listener else {
            Log::error("error: unable to bind to clipboard port: 15100");
            return
        };
        Log::info("listening on port: 15100");
        for stream in clipboard_streams.incoming() {
            let Ok(stream) = stream else {
                Log::error("error: new tcp incomming clipboard connction rejected");
                return
            };
            sender.send(stream);
        }
    });
}

pub fn handle_connection(receiver: Receiver::<TcpStream>) {
    while let Ok(mut stream) = receiver.recv() {
        stream.set_nodelay(true);
        stream.set_write_timeout(Some(Duration::from_millis(500)));
        let Some(hasher) = create_hasher(&mut stream) else {
            Log::error("error: hasher cannot be created");
            return
        };
        if let Ok(remote_address) = stream.peer_addr() {
            Log::info(format!("new incomming tcp clipboard connection from: {:?} accepted and listening...", remote_address).as_str());
        } else {
            Log::info("new incomming tcp clipboard connection accepted and listening...");
        }
        handle_message_stream(stream, hasher);
    }
}

pub fn create_hasher(stream: &mut TcpStream) -> Option<Hasher> {
    let Ok(config) = APP_CONFIG.read() else {
        Log::error("error: unable to lock n read the CONFIG - requires key to create new hasher");
        return None
    };
    let mut hasher = Hasher::from(config.key.clone());
    // to spend initial vector which is 16 bytes.
    // so that actual data will be encyrpted and decrypted with previous iv.
    let mut ignore_iv_bytes = [0u8; 16];
    stream.read_exact(&mut ignore_iv_bytes);
    hasher.decrypt_data(&mut ignore_iv_bytes);
    rand::fill(&mut ignore_iv_bytes);
    hasher.encrypt_data(&mut ignore_iv_bytes);
    stream.write_all(&ignore_iv_bytes);
    Some(hasher)
}

pub fn handle_message_stream(mut stream: TcpStream, mut hasher: Hasher) {
    let mut received_package_count = 0;
    let mut error_package_count = 0;
    // TODO: change this machine id initialization
    let mut generated_machine_id = MachineId::default();

    let mut data = Data::default();
    data.message = Some(Message::Machines(generated_machine_id.clone()));
    data.machine_name = Some(SYSTEM_CONFIG.host_name.clone());

    for _ in 0..10 {
        tcp_write(&mut stream, &mut hasher, &mut data);
    }

    generated_machine_id.invert();

    // TODO: manage tcp connections originated from this machine

    // INFO: main loop for handling a connection
    loop {
        let mut data = tcp_read(&mut stream, &mut hasher);

        // MARK: pre-checks
        if data.package_type == PackageType::Invalid {
            Log::error("package has no type - unable to interpret the data, shutdown both sockets");
            for _ in 0..10 {
                tcp_write(&mut stream, &mut hasher, &mut data);
            }
            stream.shutdown(Shutdown::Both);
            return
        };

        Log::info(format!("receive: {:?}", data.package_type).as_str());

        if data.package_type == PackageType::Error {
            error_package_count += 1;
            // TODO: this never happens
            // if received_package_count > 0 {
            //     Log::info("received an invalid package. check the security keys");
            // }
            if error_package_count > 5 {
                stream.shutdown(Shutdown::Both);
                Log::info("closing socket due to high volume of error packages");
                return
            }
        } else {
            error_package_count = 0;
        }

        if data.package_type == PackageType::Handshake {
            perform_handshake(&mut stream, &mut hasher, &mut data);
            continue
        }

        if received_package_count > -1 {
            received_package_count += 1;

            if received_package_count > 9 {
                Log::error("error: closing socket due to high volume of invalid packages");
                data.package_type = PackageType::Invalid;
                for _ in 0..10 {
                    tcp_write(&mut stream, &mut hasher, &mut data);
                }
                stream.shutdown(Shutdown::Both);
                // TODO: update connections originated from this machine
                return
            }

            match data.package_type {
                PackageType::HandshakeAck => {
                    let Some(machines) = data.message else {
                        Log::error("invalid handshake ack received: no message");
                        break
                    };
                    let Message::Machines(values) = machines else {
                        Log::error("invalid handshake ack received: no machines");
                        break
                    };
                    if generated_machine_id.is_eq(&values) {
                        Log::success("machines are a match");
                        received_package_count = -1;
                        let mut data = Data::default();
                        data.dest = 255;
                        data.package_type = PackageType::HeartbeatEx;
                        data.machine_name = Some(SYSTEM_CONFIG.host_name.clone());
                        tcp_write(&mut stream, &mut hasher, &mut data);
                    } else {
                        Log::error("machines are not equal, shutdown both connection");
                        stream.shutdown(Shutdown::Both);
                        break
                    }
                },
                PackageType::Mouse | PackageType::Heartbeat | PackageType::HeartbeatEx => {
                    if received_package_count > 5 {
                        received_package_count -=1;
                    }
                },
                _ => {
                    if received_package_count > 5 {
                        // TODO: update the machine socket status to invalid key
                        Log::error("must be invalid key");
                    } else {
                        Log::info("unexpected package");
                    }
                }
            }
            continue
        }

        // MARK: main decision making
        match data.package_type {
            PackageType::Handshake => {
                Log::error("handshake at this point should not be possible");
            },
            PackageType::HandshakeAck => {
                Log::info("skipping rest of handshake ack");
            },
            PackageType::Invalid => {
                Log::info("invalid package received");
            },
            PackageType::Error                      => { println!("packageType = Error")                        },
            PackageType::Hi                         => { println!("packageType = Hi ");                         },
            PackageType::Hello                      => { println!("packageType = Hello ");                      },
            PackageType::ByeBye                     => { println!("packageType = ByeBye ");                     },
            PackageType::Heartbeat                  => { println!("packageType = Heartbeat ");                  },
            PackageType::Awake                      => { println!("packageType = Awake ");                      },
            PackageType::HideMouse                  => { println!("packageType = HideMouse ");                  },
            PackageType::HeartbeatEx                => { println!("packageType = HeartbeatEx ");                },
            PackageType::HeartbeatExL2              => { println!("packageType = HeartbeatExL2 ");              },
            PackageType::HeartbeatExL3              => { println!("packageType = HeartbeatExL3 ");              },
            PackageType::Clipboard                  => { println!("packageType = Clipboard ");                  },
            PackageType::ClipboardDragDrop          => { println!("packageType = ClipboardDragDrop ");          },
            PackageType::ClipboardDragDropEnd       => { println!("packageType = ClipboardDragDropEnd ");       },
            PackageType::ExplorerDragDrop           => { println!("packageType = ExplorerDragDrop ");           },
            PackageType::ClipboardCapture           => { println!("packageType = ClipboardCapture ");           },
            PackageType::CaptureScreenCommand       => { println!("packageType = CaptureScreenCommand ");       },
            PackageType::ClipboardDragDropOperation => { println!("packageType = ClipboardDragDropOperation "); },
            PackageType::ClipboardDataEnd           => { println!("packageType = ClipboardDataEnd ");           },
            PackageType::MachineSwitched            => { println!("packageType = MachineSwitched ");            },
            PackageType::ClipboardAsk               => { println!("packageType = ClipboardAsk ");               },
            PackageType::ClipboardPush              => { println!("packageType = ClipboardPush ");              },
            PackageType::NextMachine                => { println!("packageType = NextMachine ");                },
            PackageType::Keyboard                   => {
                let Some(message) = data.message else {
                    Log::error("invalid message for keyboard");
                    return
                };
                let Message::KeyboardMsg(data) = message else {
                    Log::error("keyboard data is not available");
                    return
                };
                handle_keyboard_data(data);
            },
            PackageType::Mouse                      => {
                let Some(message) = data.message else {
                    Log::error("message is unavailable");
                    return
                };
                let Message::MouseMsg(data) = message else {
                    Log::error("mouse data is unavailable");
                    return
                };
                handle_mouse_data(data);
            },
            PackageType::ClipboardText              => { println!("packageType = ClipboardText ");              },
            PackageType::ClipboardImage             => { println!("packageType = ClipboardImage ");             },
            PackageType::Matrix                     => { println!("packageType = Matrix ");                     },
            PackageType::Unknown                    => { println!("packageType = Unknown");                     }
        }
    }
}

pub fn tcp_read(stream: &mut TcpStream, hasher: &mut Hasher) -> Data {
    let mut message = [0u8; 32];
    let mut machine_name = [0u8; 32];
    let mut data = Data::from(&message);

    if let Err(error) = stream.read_exact(&mut message) {
        Log::error(format!("error reading the first 32 bytes: {}", error).as_str());
        data.package_type = PackageType::Error;
        return data;
    }
    hasher.decrypt_data(&mut message);
    hasher.verify_and_update_package(&mut message);
    data = Data::from(&message);
    if data.is_big_package() {
        Log::info(format!("big package received: {:?}", data.package_type).as_str());
        if let Err(error) = stream.read_exact(&mut machine_name) {
            Log::error(format!("error reading the remaining bytes: {}", error).as_str());
            data.package_type = PackageType::Error;
            return data;
        }
        hasher.decrypt_data(&mut machine_name);
        data.update_machine_name(&machine_name);
    }
    return data;
}

pub fn tcp_write(stream: &mut TcpStream, hasher: &mut Hasher, data: &mut Data) {
    // TODO: preprocess_data(data);
    Log::info(format!("send: {:?}", data.package_type).as_str());
    if data.src == 0 {
        data.src = SYSTEM_CONFIG.host_id;
    }
    let mut bytes = data.as_bytes();
    hasher.sign_package(bytes.split_first_chunk_mut::<32>().unwrap().0);
    hasher.encrypt_data(&mut bytes);
    if let Ok(_) = stream.write_all(bytes.as_ref()) {
        stream.flush();
    } else {
        Log::error("tcp write failed");
    }
}

pub fn perform_handshake(stream: &mut TcpStream, hasher: &mut Hasher, data: &mut Data) {
    Log::info(format!("got {:?} package, performing handshake", data.package_type).as_str());
    data.package_type = PackageType::HandshakeAck;
    data.src = 0;
    data.machine_name = Some(SYSTEM_CONFIG.host_name.clone());
    data.invert_machine_id();
    tcp_write(stream, hasher, data);
}
