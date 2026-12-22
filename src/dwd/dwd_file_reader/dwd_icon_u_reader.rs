use crate::dwd::dwd_file_reader::dwd_icon_file_url_builder::DwdIconFileUrlBuilder;
use crate::dwd::forecast_run::icon_forecast_parameter::IconForecastParameter;
use crate::geo::grid::lat_lon_value_grid::LatLonValueGrid;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::converter::file_to_grid_converter::FileToGridConverter;
use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;
use crate::physics::speed::Speed;
use log::{debug, info};
use rayon::iter::ParallelIterator;
use rayon::prelude::IntoParallelIterator;
use std::ops::RangeInclusive;

pub struct DwdIconUReader;


impl DwdIconUReader {
    const MISSING_VALUE: u8 = 0xFF;


    pub fn read_u_grids(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
        vertical_level_range: &RangeInclusive<u8>,
        unstructured_grid: &UnstructuredGrid,
    ) -> Result<Vec<LatLonValueGrid<u8>>, Grib2Error> {
        debug!("reading u grids for time step {fc_step}...");

        let u_grids = vertical_level_range.clone()
            .into_par_iter()
            .map(|level| {
                debug!("reading u layers for time step {fc_step}, level {level}");
                let regular_grid = FileToGridConverter::read_unstructured_grid_from_file_and_transform(
                    &Self::get_file_url(fc_run, fc_step, level as usize),
                    Self::MISSING_VALUE,
                    Self::transform_values,
                    unstructured_grid,
                )?;

                Ok(regular_grid)
            })
            .collect();

        debug!("reading u grids for time step {fc_step} done");

        u_grids
    }


    pub fn get_file_url(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
        level: usize,
    ) -> String {
        DwdIconFileUrlBuilder::build_multi_level_file_url(fc_run, fc_step, &IconForecastParameter::U, level)
    }


    fn transform_values(value: f32) -> u8 {
        (Speed::from_mps_to_knots(value) + 128.0)
            .round()
            .min(254.0)
            .max(0.0) as u8
    }
}


#[cfg(test)]
mod tests {
    use crate::dwd::dwd_file_reader::dwd_icon_u_reader::DwdIconUReader;
    use crate::meteo_common::meteo_forecast_model::MeteoForecastModel;
    use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
    use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;
    use chrono::NaiveDate;


    #[test]
    fn it_creates_the_correct_icon_d2_file_url() {
        // given
        let fc_run = MeteoForecastRun::new(
            MeteoForecastModel::IconD2,
            NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(),
            "00".to_string(),
        );
        let fc_step = MeteoForecastRunStep::new(4, "".to_string());

        // when
        let result = DwdIconUReader::get_file_url(&fc_run, &fc_step, 11);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-d2/p/U/lvt1/150/lv1/11/r/2026-12-21T00%3A00/s/PT004H00M.grib2";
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
        let fc_step = MeteoForecastRunStep::new(3, "".to_string());

        // when
        let result = DwdIconUReader::get_file_url(&fc_run, &fc_step, 19);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-eu/p/U/lvt1/150/lv1/19/r/2026-12-21T06%3A00/s/PT003H00M.grib2";
        assert_eq!(expected, result);
    }
}