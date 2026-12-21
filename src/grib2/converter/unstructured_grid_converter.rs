use crate::geo::common::lat_lon::LatLon;
use crate::geo::common::lat_lon_extent::LatLonExtent;
use crate::geo::grid::grid_value_type::GridValueType;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::geo::grid::unstructured_value_grid::UnstructuredValueGrid;
use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::document::grib2_data_unpacker::Grib2DataUnpacker;
use crate::grib2::document::grib2_document::Grib2Document;

pub struct UnstructuredGridConverter;


impl UnstructuredGridConverter {
    pub fn create<T: GridValueType>(
        doc: &Grib2Document,
        transform_fn: fn(f32) -> T,
        missing_value: T,
        coordinates: Vec<LatLon>,
        dimensions: (usize, usize),
        lat_lon_extent: LatLonExtent,
        max_coord_dist_deg: f32,
    ) -> Result<UnstructuredValueGrid<T>, Grib2Error> {
        let unstructured_values = Grib2DataUnpacker::unpack_data_points(&doc, missing_value, transform_fn)?;

        if coordinates.len() != unstructured_values.len() {
            return Err(Grib2Error::InvalidData(
                "number of lat/lon and grib2 data points don't match".to_string(),
            ));
        }

        let mut grid = UnstructuredGrid::new(dimensions, lat_lon_extent, coordinates);
        grid.calc_coord_dist_lookup_map(max_coord_dist_deg);

        let value_grid = UnstructuredValueGrid::new(unstructured_values, missing_value, grid);

        Ok(value_grid)
    }
}
