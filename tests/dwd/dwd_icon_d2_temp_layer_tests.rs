use meteo_grib2_renderer::geo::common::lat_lon::LatLon;
use meteo_grib2_renderer::geo::common::lat_lon_extent::LatLonExtent;
use meteo_grib2_renderer::grib2::converter::file_to_grid_converter::FileToGridConverter;
use meteo_grib2_renderer::grib2::converter::regular_grid_converter::RegularGridConverter;
use meteo_grib2_renderer::grib2::converter::unstructured_grid_converter::UnstructuredGridConverter;
use meteo_grib2_renderer::meteo_chart::forecast_renderer::temp_2m_chart_renderer::Temp2mChartRenderer;
use meteo_grib2_renderer::meteo_chart::meteo_layer::meteo_temp_2m_layer::MeteoTemp2mLayer;
use meteo_grib2_renderer::netcdf::converter::netcdf_to_grid_converter::{CLAT_VAR_NAME, CLON_VAR_NAME, NetCdftoGridConverter};
use meteo_grib2_renderer::netcdf::document::netcdf_document_reader::NetCdfDocumentReader;

pub const TEMP_TEST_FILE: &str = "./tests/resources/icon-d2_germany_regular-lat-lon_single-level_2023080600_000_2d_t_2m.grib2";
pub const TEMP_TEST_FILE2: &str = "./tests/resources/icon-d2_t2m_PT000H00M.grib2";
pub const NETCDF_FILE: &str = "./tests/resources/icon_grid_0047_R19B07_L.nc";
pub const OUTPUT_IMAGE_FILE: &str = "./tests/resources/icon-d2-t_2m-meteo_chart.png";
pub const OUTPUT_IMAGE_FILE2: &str = "./tests/resources/icon-d2-t_2m-meteo_chart2.png";


#[test]
fn it_successfully_reads_an_old_format_t2m_test_file() {
    let doc = FileToGridConverter::read_single_doc_from_file_or_url(TEMP_TEST_FILE).unwrap();
    let grid = RegularGridConverter::create(&doc, -1.0).unwrap();
    let layer = MeteoTemp2mLayer::new(grid);

    let result = Temp2mChartRenderer::render_full_chart(&layer);
    assert!(!result.is_err());

    let img = result.unwrap();
    assert_eq!(746, img.height());
    assert_eq!(1215, img.width());

    img.safe_image(OUTPUT_IMAGE_FILE).unwrap();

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
    let dimensions = (1215, 746);
    let grid = UnstructuredGridConverter::create(
        &doc,
        |x| x,
        255.0,
        coordinates,
        dimensions,
        lat_lon_extent,
        0.02, // TODO
    ).unwrap();
    let regular_grid = grid.create_regular_grid();
    let layer = MeteoTemp2mLayer::new(regular_grid);

    let result = Temp2mChartRenderer::render_full_chart(&layer);
    assert!(!result.is_err());

    let img = result.unwrap();
    assert_eq!(746, img.height());
    assert_eq!(1215, img.width());

    img.safe_image(OUTPUT_IMAGE_FILE2).unwrap();
}
