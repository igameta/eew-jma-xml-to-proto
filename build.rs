fn main(){
    prost_build::compile_protos(
        &["eew-renderer-proto/quake_prefecture_v0.proto"],
        &["eew-renderer-proto/"],
    ).unwrap();
}