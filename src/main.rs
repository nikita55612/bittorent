use bittorent::{
    torrent::{magnet::MagnetLink, metainfo::MetaInfo},
    tracker::build_bep41_url_data_full,
};
use std::{net::SocketAddr, primitive, time::Duration};
use tokio::{
    io::{AsyncReadExt, AsyncWriteExt},
    net::{TcpListener, TcpSocket, TcpStream},
    time,
};

enum Message {
    KeepAlive,
    Choke,
    UnChoke,
    Interested,
    NotInterested,
}

// async fn process_socket(mut stream: TcpStream, addr: SocketAddr) {
//     let sleep = time::sleep(Duration::from_secs(30));
//     tokio::pin!(sleep);
//     let mut buf = [0u8; 68];

//     loop {
//         tokio::select! {
//             res = stream.read_exact(&mut buf) => {
//                 if let Ok(_) = res {
//                     println!("{:?}", buf);
//                     continue;
//                 }
//                 break;
//             }
//             _ = &mut sleep => {
//                 return;
//             }
//         }
//     }
// }

use bytes::{Buf, BufMut, BytesMut};

#[tokio::main]
async fn main() -> std::io::Result<()> {
    build_bep41_url_data_full(
        "/bytes/latest/bytes/buf/questions/55461617/how-do-i-convert-a-boolean-to-an-integer-in-rust/0123456789ABCDEF0123456789ABCDEF0123123456789ABCDEF012345670123456789ABCDEF0123456789ABCDEF012345670123456789ABCDEF01234567ABCDEF0123456789ABCDEF012345670123456789ABCDEF0123456789ABC9ABCDEF0123456789ABCDEF01234567",
        true,
        true,
        true,
    );

    return Ok(());

    // let uri = "magnet:?xt=urn:btih:0123456789ABCDEF0123456789ABCDEF01234567&dn=Example&tr=http://tracker.example.com/announce";
    // let link = uri.parse::<MagnetLink>().unwrap();
    // println!("Info hash: {:?}", link.info_hash.hex());
    // println!("Display name: {:?}", link.display_name);
    // println!("Trackers: {:?}", link.trackers);
    // println!("MagnetLink: {}", link);

    // let mut buf = BytesMut::with_capacity(1000);

    // // println!("{}", buf.capacity());

    let data = std::fs::read("resources/OnePiece.torrent")?;

    // Parse torrent metadata
    let metainfo = MetaInfo::from_bytes(&data).unwrap();

    if let Some(ref pieces) = metainfo.info.pieces {
        println!("Piece hashes:");
        for (i, hash) in pieces.iter().enumerate() {
            println!("{i}. {}", hash.hex());
        }
    }

    if let Some(ref files) = metainfo.info.files {
        println!("\nFiles:");
        for file in files.iter() {
            println!("Path: {:?}, Length: {}", file.path, file.length);
        }
    }

    if let Some(ref file_tree) = metainfo.info.file_tree {
        println!("\nFile tree:");
        for entry in file_tree.iter() {
            println!(
                "Path: {:?}, Length: {}, Hash: {:?}",
                entry.path,
                entry.length,
                entry.pieces_root.hex()
            );
        }
    }

    println!("\nInfo hash: {:?}", metainfo.info_hash.hex());
    println!("Root directory: {:?}", metainfo.info.name);
    println!("Piece length: {}", metainfo.info.piece_length);
    println!("Number of pieces: {}", metainfo.info.num_pieces());

    if let Some(ref announce) = metainfo.announce {
        println!("Announce URL: {announce:?}");
    }
    if let Some(ref announce_list) = metainfo.announce_list {
        println!("Announce list: {announce_list:?}");
    }

    println!("Meta version: {}", metainfo.info.meta_version());
    println!("Creation date: {:?}", metainfo.creation_date);

    // println!("{:#?}", metainfo);

    // let listener = TcpListener::bind("0.0.0.0:8080").await?;

    // loop {
    //     match listener.accept().await {
    //         Ok((socket, addr)) => process_socket(socket, addr).await,
    //         Err(e) => eprintln!("{}", e),
    //     }
    // }

    // let mut conn = TcpStream::connect("0.0.0.0:8080").await?;

    // time::sleep(Duration::from_secs(4)).await;

    // let mut buf = [0u8; 68];
    // buf[0] = 1;

    // conn.write_all(&buf).await?;

    Ok(())
}
