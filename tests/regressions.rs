use las::{Builder, Reader, Vlr, Writer};
use std::io::Cursor;
use tempfile::NamedTempFile;

#[test]
fn issue_136() {
    let mut reader = Reader::from_path("tests/data/autzen.las").unwrap();
    let points: Vec<las::Point> = reader
        .read_all()
        .unwrap()
        .points()
        .collect::<las::Result<_>>()
        .unwrap();

    let mut builder = Builder::from((1, 4));
    builder.point_format = las::point::Format::new(1).unwrap();
    let header = builder.into_header().unwrap();

    let tempfile = NamedTempFile::new().unwrap();
    let file_name = tempfile.path().to_str().unwrap().to_string();
    {
        let mut writer = Writer::from_path(&file_name, header).unwrap();
        for point in points {
            writer.write_point(point).unwrap();
        }
    }

    let reader = Reader::from_path(file_name).unwrap();
    assert_eq!(reader.header().number_of_points(), 106);
}

#[test]
fn all_evlrs_are_read() {
    let mut builder = Builder::from((1, 4));
    for data in [vec![1], vec![2; 70_000], vec![3; 3]] {
        builder.evlrs.push(Vlr {
            data,
            ..Default::default()
        });
    }
    let header = builder.into_header().unwrap();
    let writer = Writer::new(Cursor::new(Vec::new()), header).unwrap();
    let mut cursor = writer.into_inner().unwrap();
    cursor.set_position(0);

    let reader = Reader::new(cursor).unwrap();
    let lengths: Vec<_> = reader
        .header()
        .evlrs()
        .iter()
        .map(|vlr| vlr.data.len())
        .collect();
    assert_eq!(lengths, [1, 70_000, 3]);
}
