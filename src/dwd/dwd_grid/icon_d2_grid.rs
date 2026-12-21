use crate::dwd::common::dwd_error::DwdError;
use crate::geo::common::lat_lon::LatLon;
use crate::geo::common::lat_lon_extent::LatLonExtent;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::netcdf::converter::netcdf_to_grid_converter::{CLAT_VAR_NAME, CLON_VAR_NAME, NetCdftoGridConverter};
use crate::netcdf::document::netcdf_document_reader::NetCdfDocumentReader;

pub struct IconD2Grid;


pub const NETCDF_FILE: &str = "./tests/resources/icon_grid_0047_R19B07_L.nc";


impl IconD2Grid {
    pub fn read_grid_from_netcdf_file() -> Result<UnstructuredGrid, DwdError> {
        let netcdf_doc = NetCdfDocumentReader::read_file(NETCDF_FILE, vec![CLAT_VAR_NAME, CLON_VAR_NAME])?;
        let coordinates = NetCdftoGridConverter::get_lat_lon_values_from_netcdf(&netcdf_doc)?;
        let lat_lon_extent = LatLonExtent::new(
            LatLon::new(43.18, -3.94),
            LatLon::new(58.08, 20.34),
        );
        let dimensions = (1215, 746);
        let mut grid = UnstructuredGrid::new(dimensions, lat_lon_extent, coordinates);
        
        grid.calc_coord_dist_lookup_map(0.02);

        Ok(grid)
    }
}
