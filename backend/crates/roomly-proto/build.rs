fn main() -> Result<(), Box<dyn std::error::Error>> {
    let proto_dir = "../../../proto";
    let protos = [
        "../../../proto/roomly/common.proto",
        "../../../proto/roomly/identity.proto",
        "../../../proto/roomly/room.proto",
        "../../../proto/roomly/scheduler.proto",
        "../../../proto/roomly/media_control.proto",
        "../../../proto/roomly/chat.proto",
        "../../../proto/roomly/storage.proto",
    ];

    for proto in &protos {
        println!("cargo:rerun-if-changed={proto}");
    }

    let fds = protox::compile(protos, [proto_dir])?;
    tonic_build::configure()
        .build_server(true)
        .build_client(true)
        .compile_fds(fds)?;

    Ok(())
}
