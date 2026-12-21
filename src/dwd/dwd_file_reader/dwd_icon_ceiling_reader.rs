use crate::dwd::dwd_file_reader::dwd_icon_file_url_builder::DwdIconFileUrlBuilder;
use crate::dwd::forecast_run::icon_forecast_parameter::IconForecastParameter;
use crate::geo::grid::lat_lon_value_grid::LatLonValueGrid;
use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::converter::file_to_grid_converter::FileToGridConverter;
use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;


pub struct DwdIconCeilingReader;


const MISSING_VALUE: f32 = -1.0;


impl DwdIconCeilingReader {
    pub fn read_grid_from_file(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
    ) -> Result<LatLonValueGrid<f32>, Grib2Error> {
        let file_url = &Self::get_file_url(fc_run, fc_step);
        let grid = FileToGridConverter::read_rectangular_grid_from_file(
            file_url,
            MISSING_VALUE,
        )?;

        Ok(grid)
    }


    pub fn get_file_url(fc_run: &MeteoForecastRun, fc_step: &MeteoForecastRunStep) -> String {
        DwdIconFileUrlBuilder::build_single_level_file_url(fc_run, fc_step, &IconForecastParameter::Ceiling)
    }
}


#[cfg(test)]
mod tests {
    use crate::dwd::dwd_file_reader::dwd_icon_ceiling_reader::DwdIconCeilingReader;
    use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
    use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;
    use chrono::NaiveDate;


    #[test]
    fn it_creates_the_correct_icon_d2_file_url() {
        // given
        let fc_run = MeteoForecastRun::new(
            crate::meteo_common::meteo_forecast_model::MeteoForecastModel::IconD2,
            NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(),
            "06".to_string(),
        );
        let fc_step = MeteoForecastRunStep::new(25, "".to_string());

        // when
        let result = DwdIconCeilingReader::get_file_url(&fc_run, &fc_step);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-d2/p/CEILING/r/2026-12-21T06%3A00/s/PT025H00M.grib2";
        assert_eq!(expected, result);
    }


    #[test]
    fn it_creates_the_correct_icon_eu_file_url() {
        // given
        let fc_run = MeteoForecastRun::new(
            crate::meteo_common::meteo_forecast_model::MeteoForecastModel::IconEu,
            NaiveDate::from_ymd_opt(2026, 12, 21).unwrap(),
            "06".to_string(),
        );
        let fc_step = MeteoForecastRunStep::new(19, "".to_string());

        // when
        let result = DwdIconCeilingReader::get_file_url(&fc_run, &fc_step);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-eu/p/CEILING/r/2026-12-21T06%3A00/s/PT019H00M.grib2";
        assert_eq!(expected, result);
    }
}
