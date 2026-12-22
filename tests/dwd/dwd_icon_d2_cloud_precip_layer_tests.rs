use meteo_grib2_renderer::dwd::dwd_grid::icon_d2_grid::IconD2Grid;
use meteo_grib2_renderer::grib2::converter::file_to_grid_converter::FileToGridConverter;
use meteo_grib2_renderer::grib2::converter::unstructured_grid_converter::UnstructuredGridConverter;
use meteo_grib2_renderer::meteo_chart::forecast_renderer::cloud_precip_chart_renderer::CloudPrecipChartRenderer;
use meteo_grib2_renderer::meteo_chart::meteo_layer::meteo_cloud_precip_layer::MeteoCloudPrecipLayer;
use meteo_grib2_renderer::netcdf::converter::netcdf_to_grid_converter::{CLAT_VAR_NAME, CLON_VAR_NAME, NetCdftoGridConverter};
use meteo_grib2_renderer::netcdf::document::netcdf_document_reader::NetCdfDocumentReader;


pub const NETCDF_FILE: &str = "./resources/icon_grid_0047_R19B07_L.nc";
pub const CLCT_TEST_FILE: &str = "./tests/resources/icon-d_clct_mod_PT002H00M.grib2";
pub const PREC0_TEST_FILE: &str = "./tests/resources/icon-d_tot_prec_PT001H00M.grib2";
pub const PREC1_TEST_FILE: &str = "./tests/resources/icon-d_tot_prec_PT002H00M.grib2";
pub const OUTPUT_IMAGE_FILE: &str = "./icon-d2-cloud-precip-meteo_chart.png";


#[test]
fn it_successfully_reads_a_precip_test_file() {
    let netcdf_doc = NetCdfDocumentReader::read_file(NETCDF_FILE, vec![CLAT_VAR_NAME, CLON_VAR_NAME]).unwrap();
    let coordinates = NetCdftoGridConverter::get_lat_lon_values_from_netcdf(&netcdf_doc).unwrap();

    let clct_doc = FileToGridConverter::read_single_doc_from_file_or_url(CLCT_TEST_FILE).unwrap();
    let prec0_doc = FileToGridConverter::read_single_doc_from_file_or_url(PREC0_TEST_FILE).unwrap();
    let prec1_doc = FileToGridConverter::read_single_doc_from_file_or_url(PREC1_TEST_FILE).unwrap();

    let clct_unstructured_grid = UnstructuredGridConverter::create(
        &clct_doc,
        |x| x,
        255.0,
        coordinates.clone(),
        IconD2Grid::REGULAR_GRID_DIMENSIONS,
        IconD2Grid::get_lat_lon_extent(),
        IconD2Grid::MAX_DEG_COORD_DIST,
    ).unwrap();
    let prec0_unstructured_grid = UnstructuredGridConverter::create(
        &prec0_doc,
        |x| x,
        255.0,
        coordinates.clone(),
        IconD2Grid::REGULAR_GRID_DIMENSIONS,
        IconD2Grid::get_lat_lon_extent(),
        IconD2Grid::MAX_DEG_COORD_DIST,
    ).unwrap();
    let prec1_unstructured_grid = UnstructuredGridConverter::create(
        &prec1_doc,
        |x| x,
        255.0,
        coordinates.clone(),
        IconD2Grid::REGULAR_GRID_DIMENSIONS,
        IconD2Grid::get_lat_lon_extent(),
        IconD2Grid::MAX_DEG_COORD_DIST,
    ).unwrap();

    let clct_regular_grid = clct_unstructured_grid.create_regular_grid();
    let prec0_regular_grid = prec0_unstructured_grid.create_regular_grid();
    let prec1_regular_grid = prec1_unstructured_grid.create_regular_grid();

    let layer = MeteoCloudPrecipLayer::new(clct_regular_grid, prec0_regular_grid, prec1_regular_grid).unwrap();
    let img = CloudPrecipChartRenderer::render_full_chart(&layer).unwrap();

    img.safe_image(OUTPUT_IMAGE_FILE).unwrap();

    assert!(true);
}
