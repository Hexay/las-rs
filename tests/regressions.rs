use las::{Builder, Color, Point, Reader, Writer};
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
fn nir_of_zero_can_be_copied() {
    let mut builder = Builder::from((1, 4));
    builder.point_format = las::point::Format::new(8).unwrap();
    let header = builder.into_header().unwrap();
    let point = Point {
        gps_time: Some(0.),
        color: Some(Color::default()),
        nir: Some(0),
        ..Default::default()
    };

    let mut writer = Writer::new(Cursor::new(Vec::new()), header.clone()).unwrap();
    writer.write_point(point).unwrap();
    let mut cursor = writer.into_inner().unwrap();
    cursor.set_position(0);

    let mut reader = Reader::new(cursor).unwrap();
    let points = reader.read_all().unwrap();
    let point = points.points().next().unwrap().unwrap();
    assert_eq!(point.nir, Some(0));
    let mut writer = Writer::new(Cursor::new(Vec::new()), header).unwrap();
    writer.write_point(point).unwrap();
}
