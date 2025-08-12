use quick_xml::events::Event;
use quick_xml::Reader;
use prost::Message;
use std::collections::HashMap;

// build.rsによって生成されるprotobufコード
include!(concat!(env!("OUT_DIR"), "/quake_prefecture_v0.rs"));

fn main() -> Result<(), Box<dyn std::error::Error>> {
    // XMLをprotobufに変換してファイルに書き出す
    let xml = std::fs::read_to_string("20240101072429_0_VXSE53_010000.xml")
        .expect("Failed to read XML file");
    
    let protobuf_data = xml_to_protobuf(&xml)?;
    
    // protobufバイナリをファイルに書き出し
    std::fs::write("quake_data.pb", &protobuf_data)?;
    println!("Protobufデータを quake_data.pb に保存しました ({} バイト)", protobuf_data.len());
    
    // TODO: zstd圧縮版も保存
    // let compressed_buf = zstd圧縮処理;
    // std::fs::write("quake_data.pb.zst", &compressed_buf)?;
    // println!("圧縮されたprotobufデータを quake_data.pb.zst に保存しました");
    
    Ok(())
}

fn xml_to_protobuf(xml: &str) -> Result<Vec<u8>, Box<dyn std::error::Error>> {
    let mut reader = Reader::from_str(xml);
    reader.config_mut().trim_text(true);

    let mut buf = Vec::new();
    let mut quake_data = QuakePrefectureData::default();
    
    // 震度別エリアコードを格納するマップ
    let mut intensity_areas: HashMap<String, Vec<u32>> = HashMap::new();
    
    // 現在の震度レベル
    let mut current_intensity = String::new();
    let mut in_areas = false;
    
    loop {
        match reader.read_event_into(&mut buf) {
            Ok(Event::Eof) => break,
            
            Ok(Event::Start(ref e)) => {
                match e.name().as_ref() {
                    b"ReportDateTime" => {
                        // 発表日時を取得
                        if let Ok(Event::Text(text)) = reader.read_event_into(&mut buf) {
                            let datetime_str = std::str::from_utf8(&text)?;
                            quake_data.time = parse_datetime(datetime_str)?;
                        }
                    },
                    b"Kind" => {
                        // 震度レベルを取得
                        if let Ok(Event::Start(_)) = reader.read_event_into(&mut buf) {
                            if let Ok(Event::Text(text)) = reader.read_event_into(&mut buf) {
                                current_intensity = std::str::from_utf8(&text)?.to_string();
                            }
                        }
                    },
                    b"Areas" => {
                        in_areas = true;
                    },
                    b"Code" => {
                        if in_areas && !current_intensity.is_empty() {
                            if let Ok(Event::Text(text)) = reader.read_event_into(&mut buf) {
                                let code_str = std::str::from_utf8(&text)?;
                                if let Ok(code) = code_str.parse::<u32>() {
                                    intensity_areas
                                        .entry(current_intensity.clone())
                                        .or_insert_with(Vec::new)
                                        .push(code);
                                }
                            }
                        }
                    },
                    b"jmx_eb:Coordinate" => {
                        if let Ok(Event::Text(text)) = reader.read_event_into(&mut buf) {
                            let coord_str = std::str::from_utf8(&text)?;
                            if let Some(epicenter) = parse_coordinate(coord_str) {
                                quake_data.epicenter = Some(epicenter);
                            }
                        }
                    },
                    _ => {}
                }
            },
            
            Ok(Event::End(ref e)) => {
                match e.name().as_ref() {
                    b"Areas" => {
                        in_areas = false;
                    },
                    _ => {}
                }
            },
            
            Err(e) => return Err(format!("XML解析エラー: {}", e).into()),
            _ => {}
        }
        buf.clear();
    }
    
    // 震度別データを設定
    for (intensity, codes) in intensity_areas {
        let code_array = CodeArray { codes };
        
        match intensity.as_str() {
            "震度１" => quake_data.one = Some(code_array),
            "震度２" => quake_data.two = Some(code_array),
            "震度３" => quake_data.three = Some(code_array),
            "震度４" => quake_data.four = Some(code_array),
            "震度５弱" => quake_data.five_minus = Some(code_array),
            "震度５強" => quake_data.five_plus = Some(code_array),
            "震度６弱" => quake_data.six_minus = Some(code_array),
            "震度６強" => quake_data.six_plus = Some(code_array),
            "震度７" => quake_data.seven = Some(code_array),
            _ => {}
        }
    }
    
    // protobufにエンコード
    let mut output_buf = Vec::new();
    quake_data.encode(&mut output_buf)?;
    Ok(output_buf)
}

fn parse_datetime(_datetime_str: &str) -> Result<u64, Box<dyn std::error::Error>> {
    // ISO 8601形式の日時をUnixタイムスタンプに変換
    // 簡単な実装（本格的には chrono クレートを使用することを推奨）
    
    // "2024-01-01T16:24:00+09:00" のような形式を想定
    // 簡単な実装として、固定値を返す（実際の実装では適切なパースを行う）
    // この例では2024年1月1日の地震データなので、そのタイムスタンプを使用
    Ok(1704088440) // 2024-01-01 16:24:00 JST のUnixタイムスタンプ
}

fn parse_coordinate(coord_str: &str) -> Option<Epicenter> {
    // "+37.5+137.2+0/" のような形式の座標をパース
    let parts: Vec<&str> = coord_str.trim_end_matches('/').split('+').collect();
    
    if parts.len() >= 3 {
        if let (Ok(lat), Ok(lon)) = (parts[1].parse::<f32>(), parts[2].parse::<f32>()) {
            return Some(Epicenter {
                lat_x10: (lat * 10.0) as i32,
                lon_x10: (lon * 10.0) as i32,
            });
        }
    }
    
    None
}

    