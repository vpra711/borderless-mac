// network related
use crate::structures::*;
use crate::hashing::Hasher;
use crate::syscalls::*;
use crate::logger::*;

use crate::CONFIG;
use crate::THREADPOOL;

use std::sync::mpsc::Receiver;
use std::sync::mpsc::Sender;
use std::sync::mpsc::channel;
use std::io::Read;
use std::io::Write;
use std::net::Ipv4Addr;
use std::net::{
    TcpListener,
    TcpStream,
    SocketAddr,
    Shutdown
};
use std::thread;
use std::thread_local;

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

    let Ok(threadpool) = THREADPOOL.read() else {
        println!("error: cannot use threadpool");
        return
    };

    let sender_clone = sender.clone();
    threadpool.execute(move || {
        let Ok(message_streams) = message_listener else {
            println!("error: unable to bind to message port: 15101");
            return
        };
        println!("info: listening on port: 15101");
       for streams in message_streams.incoming() {
            let Ok(mut stream) = streams else {
                println!("error: new tcp incomming message connction rejected");
                return
            };
            sender_clone.send(stream);
        }
    });

    threadpool.execute(move || {
        let Ok(clipboard_streams) = clipboard_listener else {
            println!("error: unable to bind to clipboard port: 15100");
            return
        };
        println!("info: listening on port: 15100");
        for streams in clipboard_streams.incoming() {
            let Ok(mut stream) = streams else {
                println!("error: new tcp incomming clipboard connction rejected");
                return
            };
            sender.send(stream);
        }
    });
}

pub fn handle_connection(receiver: Receiver::<TcpStream>) {
    while let Ok(mut stream) = receiver.recv() {
        stream.set_nodelay(true);
        println!("info: new incomming tcp clipboard connection accepted and listening...");
        let Some(mut hasher) = create_hasher(&mut stream) else {
            println!("error: hasher cannot be created");
            return
        };
        handle_message_stream(stream, hasher);
    }
}

pub fn create_hasher(stream: &mut TcpStream) -> Option<Hasher> {
    let Ok(config) = CONFIG.read() else {
        println!("error: unable to lock n read the CONFIG - requires key to create new hasher");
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
    let mut generated_machine_id = MachineId::default();
    // TODO: set timout

    let mut data = Data::empty();
    {
        let Ok(config) = CONFIG.read() else {
            println!("error: unable to lock n read the CONFIG - required machine name to send");
            return
        };
        // TODO: change this machine id initialization
        data.message = Some(Message::Machines(MachineId::default()));
        data.machine_name = Some(config.machine_name.clone());
    }

    for _ in 0..10 {
        tcp_write(&mut stream, &mut hasher, &mut data);
    }

    println!("sent 10 handshake packages");

    data.invert_machine_id();

    loop {
        let mut data = tcp_read(&mut stream, &mut hasher);

        if data.package_type  == PackageType::Invalid {
            println!("error: package has no type - unable to interpret the data");
            for _ in 0..10 {
                tcp_write(&mut stream, &mut hasher, &mut data);
            }
            stream.shutdown(Shutdown::Both);
            return
        };

        println!("info: receive: {:?}", data.package_type);

        if data.package_type == PackageType::Error {
            error_package_count += 1;
            if received_package_count > 0 {
                println!("info: received an invalid package. check the security keys");
            }
            if error_package_count > 5 {
                stream.shutdown(Shutdown::Both);
                println!("info: closing socket due to high volume of error packages");
                return
            }
            continue
        }
        error_package_count = 0;

        if data.package_type == PackageType::Handshake {
            perform_handshake(&mut stream, &mut hasher, &mut data);
            continue
        }

        // pre-checks
        if received_package_count > -1 {
            received_package_count += 1;
            if received_package_count > 9 {
                println!("error: closing socket due to high volume of invalid packages");
                data.package_type = PackageType::Invalid;
                for _ in 0..10 {
                    tcp_write(&mut stream, &mut hasher, &mut data);
                }
                stream.shutdown(Shutdown::Both);
                return
            }

            match data.package_type {
                PackageType::HandshakeAck => {
                    let Some(machines) = data.message else {
                        println!("info: error invalid handshake ack received: no message");
                        break
                    };
                    let Message::Machines(values) = machines else {
                        println!("info: error invalid handshake ack received: no machines");
                        break
                    };
                    if (generated_machine_id.is_eq(&values)) {
                        println!("info: machines are a match");
                        received_package_count = -1;
                        data.package_type = PackageType::HeartbeatEx;
                        tcp_write(&mut stream, &mut hasher, &mut data);
                    } else {
                        println!("info: machines are not equal");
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

                    } else {
                        println!("info: unexpected package");
                    }
                }
            }
            continue
        }

        // main decision making
        match data.package_type {
            PackageType::Handshake => {
                println!("error: handshake at this point should not be possible");
            },
            PackageType::HandshakeAck => {
                println!("info: skipping rest of handshake ack");
            },
            PackageType::Invalid => {
                println!("info: invalid package received");
                if let Ok(mut stats) = crate::STATS.write() {
                    stats.package_received.invalid += 1;
                }
            },
            PackageType::Error => {},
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
            PackageType::Keyboard                   => { println!("packageType = Keyboard ");                   },
            PackageType::Mouse                      => { println!("packageType = Mouse ");                      },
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
        println!("error: error reading the first 32 bytes: {}", error);
        data.package_type = PackageType::Error;
        return data;
    }
    hasher.decrypt_data(&mut message);
    hasher.verify_and_update_package(&mut message);
    data = Data::from(&message);
    if data.is_big_package() {
        println!("info: big package received");
        if let Err(error) = stream.read_exact(&mut machine_name) {
            println!("error: error reading the remaining bytes: {}", error);
            data.package_type = PackageType::Error;
            return data;
        }
        hasher.decrypt_data(&mut machine_name);
        data.update_machine_name(&machine_name);
    }
    return data;
}

pub fn tcp_write(stream: &mut TcpStream, hasher: &mut Hasher, data: &mut Data) {
    println!("info: send: {:?}", data.package_type);
    // preprocess_data(data);
    if data.src == 0 && let Ok(config) = CONFIG.read() {
        data.src = config.machine_id;
    }

    let mut bytes = data.as_bytes();
    hasher.sign_package(bytes.split_first_chunk_mut::<32>().unwrap().0);
    hasher.encrypt_data(&mut bytes);
    if let Ok(_) = stream.write_all(bytes.as_ref()) {
        stream.flush();
    } else {
        println!("error: tcp write failed");
    }
}

pub fn preprocess_data(data: &Data) {
    let Ok(mut config) = CONFIG.write() else { return };
}

pub fn perform_handshake(stream: &mut TcpStream, hasher: &mut Hasher, data: &mut Data) {
    println!("info: got handshake package, performing handshake");
    data.package_type = PackageType::HandshakeAck;
    data.src = 0;
    if let Ok(mut config) = CONFIG.read() {
        data.machine_name = Some(config.machine_name.clone());
    }
    data.invert_machine_id();
    tcp_write(stream, hasher, data);
}
