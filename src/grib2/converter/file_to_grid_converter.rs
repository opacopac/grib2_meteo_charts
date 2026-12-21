use crate::geo::grid::grid_value_type::GridValueType;
use crate::geo::grid::lat_lon_value_grid::LatLonValueGrid;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::geo::grid::unstructured_value_grid::UnstructuredValueGrid;
use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::converter::regular_grid_converter::RegularGridConverter;
use crate::grib2::document::grib2_data_unpacker::Grib2DataUnpacker;
use crate::grib2::document::grib2_document::Grib2Document;
use crate::grib2::document::grib2_document_reader::Grib2DocumentReader;
use crate::system::file_helper::FileHelper;
use rayon::iter::ParallelIterator;
use rayon::prelude::IntoParallelIterator;
use std::fs::File;
use std::io::BufReader;
use std::ops::RangeInclusive;

pub struct FileToGridConverter;


impl FileToGridConverter {
    pub fn read_single_doc_from_file_or_url(file_or_url: &str) -> Result<Grib2Document, Grib2Error> {
        if Self::is_url(file_or_url) {
            let mut reader = FileHelper::get_url_reader(&file_or_url)?;

            Grib2DocumentReader::read_single_doc_from_stream(&mut reader)
        } else {
            let file = File::open(file_or_url)?;
            let mut reader = BufReader::new(file);

            Grib2DocumentReader::read_single_doc_from_stream(&mut reader)
        }
    }


    pub fn read_multi_doc_from_file_or_url(file_or_url: &str) -> Result<Vec<Grib2Document>, Grib2Error> {
        if Self::is_url(file_or_url) {
            let mut reader = FileHelper::get_url_reader(&file_or_url)?;

            Grib2DocumentReader::read_multi_doc_from_stream(&mut reader)
        } else {
            let file = File::open(file_or_url)?;
            let mut reader = BufReader::new(file);

            Grib2DocumentReader::read_multi_doc_from_stream(&mut reader)
        }
    }


    pub fn read_rectangular_grid_from_file(
        file_url: &str,
        missing_value: f32,
    ) -> Result<LatLonValueGrid<f32>, Grib2Error> {
        let doc = Self::read_single_doc_from_file_or_url(&file_url)?;
        let grid = RegularGridConverter::create(&doc, missing_value)?;

        Ok(grid)
    }


    pub fn read_rectangular_grid_from_file_and_transform<T: GridValueType>(
        file_url: &str,
        missing_value: T,
        transform_fn: fn(f32) -> T,
    ) -> Result<LatLonValueGrid<T>, Grib2Error> {
        let doc = Self::read_single_doc_from_file_or_url(&file_url)?;
        let grid = RegularGridConverter::create_and_transform(&doc, missing_value, transform_fn)?;

        Ok(grid)
    }


    pub fn read_unstructured_grid_from_file_and_transform<T: GridValueType>(
        file_url: &str,
        missing_value: T,
        transform_fn: fn(f32) -> T,
        unstructured_grid: &UnstructuredGrid,
    ) -> Result<LatLonValueGrid<T>, Grib2Error> {
        let doc = Self::read_single_doc_from_file_or_url(&file_url)?;
        let unstructured_values = Grib2DataUnpacker::unpack_data_points(&doc, missing_value, transform_fn)?;
        let value_grid = UnstructuredValueGrid::new(unstructured_values, missing_value, unstructured_grid.clone());
        let regular_grid = value_grid.create_regular_grid();

        Ok(regular_grid)
    }


    pub fn read_multi_unstructured_grids_from_file_and_transform<T: GridValueType>(
        file_url: &str,
        missing_value: T,
        transform_fn: fn(f32) -> T,
        unstructured_grid: &UnstructuredGrid,
        filter_doc_indexes: Option<&RangeInclusive<usize>>,
    ) -> Result<Vec<LatLonValueGrid<T>>, Grib2Error> {
        let docs = Self::read_multi_doc_from_file_or_url(&file_url)?;
        let filtered_docs: Vec<&_> = match filter_doc_indexes {
            Some(range) => docs.iter().enumerate()
                .filter_map(|(i, doc)| range.contains(&i).then_some(doc))
                .collect(),
            None => docs.iter().collect(),
        };

        let regular_grids = filtered_docs
            .into_par_iter()
            .map(|doc| {
                let unstructured_values = Grib2DataUnpacker::unpack_data_points(&doc, missing_value, transform_fn)?;
                let value_grid = UnstructuredValueGrid::new(unstructured_values, missing_value, unstructured_grid.clone());
                let regular_grid = value_grid.create_regular_grid();

                Ok(regular_grid)
            })
            .collect::<Result<Vec<_>, Grib2Error>>()?;

        Ok(regular_grids)
    }


    fn is_url(file_or_url: &str) -> bool {
        file_or_url.starts_with("http://") || file_or_url.starts_with("https://")
    }
}
