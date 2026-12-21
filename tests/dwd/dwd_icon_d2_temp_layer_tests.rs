use meteo_grib2_renderer::geo::common::lat_lon::LatLon;
use meteo_grib2_renderer::geo::common::lat_lon_extent::LatLonExtent;
use meteo_grib2_renderer::grib2::converter::file_to_grid_converter::FileToGridConverter;
use meteo_grib2_renderer::grib2::converter::regular_grid_converter::RegularGridConverter;
use meteo_grib2_renderer::grib2::converter::unstructured_grid_converter::UnstructuredGridConverter;
use meteo_grib2_renderer::meteo_chart::meteo_layer::meteo_precip_layer::MeteoPrecipLayer;
use meteo_grib2_renderer::meteo_chart::meteo_layer::meteo_temp_2m_layer::MeteoTemp2mLayer;
use meteo_grib2_renderer::netcdf::converter::netcdf_to_grid_converter::{NetCdftoGridConverter, CLAT_VAR_NAME, CLON_VAR_NAME};
use meteo_grib2_renderer::netcdf::document::netcdf_document_reader::NetCdfDocumentReader;
use meteo_grib2_renderer::physics::temperature::Temperature;

pub const TEMP_TEST_FILE: &str = "./tests/resources/icon-d2_germany_regular-lat-lon_single-level_2023080600_000_2d_t_2m.grib2";
pub const TEMP_TEST_FILE2: &str = "./tests/resources/icon-d2_t2m_PT000H00M.grib2";
pub const NETCDF_FILE: &str = "./tests/resources/icon_grid_0047_R19B07_L.nc";


#[test]
fn it_successfully_reads_an_old_format_t2m_test_file() {
    let doc = FileToGridConverter::read_single_doc_from_file_or_url(TEMP_TEST_FILE).unwrap();
    let grid = RegularGridConverter::create(&doc, -1.0).unwrap();
    let _layer = MeteoPrecipLayer::new(grid);

    assert!(true);
}


#[test]
fn it_successfully_reads_a_new_format_t2m_test_file2() {
    let doc = FileToGridConverter::read_single_doc_from_file_or_url(TEMP_TEST_FILE2).unwrap();
    let netcdf_doc = NetCdfDocumentReader::read_file(NETCDF_FILE, vec![CLAT_VAR_NAME, CLON_VAR_NAME]).unwrap();
    let coordinates = NetCdftoGridConverter::get_lat_lon_values_from_netcdf(&netcdf_doc).unwrap();
    let lat_lon_extent = LatLonExtent::new(
        LatLon::new(43.18, -3.94),
        LatLon::new(58.08, 20.34),
    );
    let dimensions = (746, 1215);
    let grid = UnstructuredGridConverter::create(
        &doc,
        |x| Temperature::from_kelvin_to_celsius(x),
        255.0,
        coordinates,
        dimensions,
        lat_lon_extent,
        0.02, // TODO
    ).unwrap();
    let regular_grid = grid.create_regular_grid();
    let _layer = MeteoTemp2mLayer::new(regular_grid);

    assert!(true);
}
