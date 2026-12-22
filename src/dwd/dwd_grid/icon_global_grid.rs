use crate::dwd::common::dwd_error::DwdError;
use crate::geo::common::lat_lon::LatLon;
use crate::geo::common::lat_lon_extent::LatLonExtent;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::netcdf::converter::netcdf_to_grid_converter::{CLAT_VAR_NAME, CLON_VAR_NAME, NetCdftoGridConverter};
use crate::netcdf::document::netcdf_document_reader::NetCdfDocumentReader;


pub struct IconGlobalGrid;


impl IconGlobalGrid {
    // source: http://icon-downloads.mpimet.mpg.de/dwd_grids.xml
    pub const NETCDF_FILE: &str = "./resources/icon_grid_0026_R03B07_G.nc";
    pub const MIN_LAT: f32 = -85.05;
    pub const MAX_LAT: f32 = 85.05;
    pub const MIN_LON: f32 = -179.99;
    pub const MAX_LON: f32 = 179.99;
    pub const MAX_DEG_COORD_DIST: f32 = 0.7;
    pub const REGULAR_GRID_DIMENSIONS: (usize, usize) = (4096, 4096);


    pub fn get_lat_lon_extent() -> LatLonExtent {
        LatLonExtent::new(
            LatLon::new(Self::MIN_LAT, Self::MIN_LON),
            LatLon::new(Self::MAX_LAT, Self::MAX_LON),
        )
    }


    pub fn read_grid_from_netcdf_file() -> Result<UnstructuredGrid, DwdError> {
        let netcdf_doc = NetCdfDocumentReader::read_file(Self::NETCDF_FILE, vec![CLAT_VAR_NAME, CLON_VAR_NAME])?;
        let coordinates = NetCdftoGridConverter::get_lat_lon_values_from_netcdf(&netcdf_doc)?;
        let mut grid = UnstructuredGrid::new(
            Self::REGULAR_GRID_DIMENSIONS,
            Self::get_lat_lon_extent(),
            coordinates,
        );

        grid.calc_coord_dist_lookup_map(Self::MAX_DEG_COORD_DIST);

        Ok(grid)
    }
}
