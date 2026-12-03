//! [`eg4_bridge::eg4::packet_decoder::PacketDecoder`] framing, checksum, and stream behaviour using
//! the same golden bytes as the parser tests.

use super::golden::{self, ALL_DECODE_OK};
use bytes::BytesMut;
use eg4_bridge::eg4::packet::Parser;
use eg4_bridge::eg4::packet_decoder::PacketDecoder;
use std::io::ErrorKind;
use tokio_util::codec::Decoder;

#[test]
fn decoder_emits_same_packet_as_parser_for_all_golden_frames() {
    for frame in ALL_DECODE_OK {
        let expected = Parser::parse(frame).unwrap();
        let mut dec = PacketDecoder::new();
        let mut buf = BytesMut::from_iter(frame.iter().copied());
        let got = dec.decode(&mut buf).expect("decode").expect("full frame");
        assert_eq!(got, expected);
        assert!(buf.is_empty(), "decoder should consume entire frame");
    }
}

#[test]
fn decoder_accepts_19_byte_heartbeat_frame() {
    let frame = golden::HEARTBEAT;
    let expected = Parser::parse(frame).expect("parser accepts heartbeat");
    let mut dec = PacketDecoder::new();
    let mut buf = BytesMut::from_iter(frame.iter().copied());
    let got = dec.decode(&mut buf).expect("decoder accepts 19-byte heartbeat").expect("full frame");
    assert_eq!(got, expected);
    assert!(buf.is_empty());
}

#[test]
fn tcp_frame_factory_matches_wire_format() {
    use eg4_bridge::eg4::inverter::Serial;
    use eg4_bridge::eg4::packet::{DeviceFunction, Heartbeat, Packet, TcpFrameFactory, TranslatedData};
    use std::str::FromStr;

    let datalog = Serial::from_str("2222222222").unwrap();
    let factory = TcpFrameFactory::new(datalog);

    let hb = Packet::Heartbeat(Heartbeat { datalog });
    let hb_bytes = factory.create_frame(&hb).unwrap();
    assert_eq!(hb_bytes.as_slice(), golden::HEARTBEAT);

    let read_input = Packet::TranslatedData(TranslatedData {
        datalog: Serial::from_str("XXXXXXXXXX").unwrap(),
        device_function: DeviceFunction::ReadInput,
        inverter: Serial::from_str("XXXXXXXXXX").unwrap(),
        register: 12,
        values: vec![1, 0],
    });
    let x_factory = TcpFrameFactory::new(Serial::from_str("XXXXXXXXXX").unwrap());
    let frame = x_factory.create_frame(&read_input).unwrap();
    assert_eq!(
        frame,
        vec![
            161, 26, 1, 0, 32, 0, 1, 194, 88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 18, 0, 0, 4,
            88, 88, 88, 88, 88, 88, 88, 88, 88, 88, 12, 0, 1, 0, 220, 47
        ]
    );
}

#[test]
fn decoder_waits_for_partial_frame_then_decodes() {
    let frame = golden::READ_PARAM_REPLY;
    let mut dec = PacketDecoder::new();
    let mut buf = BytesMut::from_iter(frame[..10].iter().copied());
    assert!(dec.decode(&mut buf).unwrap().is_none());
    assert_eq!(buf.len(), 10);
    buf.extend_from_slice(&frame[10..]);
    let got = dec.decode(&mut buf).unwrap().unwrap();
    assert_eq!(got, Parser::parse(frame).unwrap());
    assert!(buf.is_empty());
}

#[test]
fn decoder_two_frames_back_to_back() {
    let a = golden::READ_PARAM_REPLY;
    let b = golden::WRITE_PARAM_REPLY;
    let mut dec = PacketDecoder::new();
    let mut buf = BytesMut::new();
    buf.extend_from_slice(a);
    buf.extend_from_slice(b);

    let p1 = dec.decode(&mut buf).unwrap().unwrap();
    let p2 = dec.decode(&mut buf).unwrap().unwrap();
    assert_eq!(p1, Parser::parse(a).unwrap());
    assert_eq!(p2, Parser::parse(b).unwrap());
    assert!(buf.is_empty());
}

#[test]
fn decoder_rejects_bad_magic() {
    let mut frame = golden::HEARTBEAT.to_vec();
    frame[0] = 0;
    let mut dec = PacketDecoder::new();
    let mut buf = BytesMut::from_iter(frame);
    let err = dec.decode(&mut buf).expect_err("invalid header");
    assert_eq!(err.kind(), ErrorKind::InvalidData);
}

#[test]
fn decoder_rejects_modbus_crc_mismatch_on_translated_data() {
    let mut frame = golden::READ_HOLD_REPLY.to_vec();
    let n = frame.len();
    frame[n - 1] ^= 0xff;
    let mut dec = PacketDecoder::new();
    let mut buf = BytesMut::from_iter(frame);
    let err = dec.decode(&mut buf).expect_err("checksum");
    assert_eq!(err.kind(), ErrorKind::InvalidData);
    assert!(
        err.to_string().contains("Checksum mismatch"),
        "unexpected error: {err}"
    );
}
