use crate::dwd::common::dwd_error::DwdError;
use crate::dwd::dwd_file_reader::dwd_icon_file_url_builder::DwdIconFileUrlBuilder;
use crate::dwd::forecast_run::icon_forecast_parameter::IconForecastParameter;
use crate::geo::grid::lat_lon_value_grid::LatLonValueGrid;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::grib2::converter::file_to_grid_converter::FileToGridConverter;
use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;
use crate::physics::length::Length;
use log::{debug, info};
use rayon::iter::ParallelIterator;
use rayon::prelude::IntoParallelIterator;
use std::ops::RangeInclusive;

pub struct DwdIconHhlReader;


impl DwdIconHhlReader {
    const MISSING_VALUE: u8 = 0;


    pub fn read_hhl_grids(
        fc_run: &MeteoForecastRun,
        vertical_level_range: &RangeInclusive<u8>,
        unstructured_grid: &UnstructuredGrid,
    ) -> Result<Vec<LatLonValueGrid<u8>>, DwdError> {
        info!("reading hhl grids for {fc_run}...");

        let hhl_grids = vertical_level_range.clone()
            .into_par_iter()
            .map(|level| {
                debug!("reading hhl layers for level {level}");
                let regular_grid = FileToGridConverter::read_unstructured_grid_from_file_and_transform(
                    &Self::get_file_url(&fc_run, level as usize),
                    Self::MISSING_VALUE,
                    Self::transform_values,
                    unstructured_grid,
                )?;

                Ok(regular_grid)
            }).collect();

        info!("reading hhl grids done for {fc_run}.");

        hhl_grids
    }


    fn get_file_url(fc_run: &MeteoForecastRun, level: usize) -> String {
        let fc_step = MeteoForecastRunStep::new(0, "".to_string());
        DwdIconFileUrlBuilder::build_multi_level_file_url(fc_run, &fc_step, &IconForecastParameter::Hhl, level)
    }


    fn transform_values(value: f32) -> u8 {
        (Length::from_meters_to_feet(value) / 100.0) as u8
    }
}


#[cfg(test)]
mod tests {
    use crate::dwd::dwd_file_reader::dwd_icon_hhl_reader::DwdIconHhlReader;
    use crate::meteo_common::meteo_forecast_model::MeteoForecastModel;
    use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
    use chrono::NaiveDate;


    #[test]
    fn it_creates_the_correct_icon_dw_file_url() {
        // given
        let fc_run = MeteoForecastRun::new(
            MeteoForecastModel::IconD2,
            NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(),
            "00".to_string(),
        );

        // when
        let result = DwdIconHhlReader::get_file_url(&fc_run, 10);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-d2/p/HHL/lvt1/150/lv1/10/r/2026-12-21T00%3A00/s/PT000H00M.grib2";
        assert_eq!(expected, result);
    }


    #[test]
    fn it_creates_the_correct_icon_eu_file_url() {
        // given
        let fc_run = MeteoForecastRun::new(
            MeteoForecastModel::IconEu,
            NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(),
            "06".to_string(),
        );

        // when
        let result = DwdIconHhlReader::get_file_url(&fc_run, 9);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-eu/p/HHL/lvt1/150/lv1/9/r/2026-12-21T06%3A00/s/PT000H00M.grib2";
        assert_eq!(expected, result);
    }
}
