use crate::dwd::dwd_file_reader::dwd_icon_file_url_builder::DwdIconFileUrlBuilder;
use crate::dwd::forecast_run::icon_forecast_parameter::IconForecastParameter;
use crate::geo::grid::lat_lon_value_grid::LatLonValueGrid;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::converter::file_to_grid_converter::FileToGridConverter;
use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;


pub struct DwdIconU10mReader;


impl DwdIconU10mReader {
    const MISSING_VALUE: f32 = -1.0;


    pub fn read_grid(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
        unstructured_grid: &UnstructuredGrid,
    ) -> Result<LatLonValueGrid<f32>, Grib2Error> {
        let regular_grid = FileToGridConverter::read_unstructured_grid_from_file_and_transform(
            &Self::get_file_url(fc_run, fc_step),
            Self::MISSING_VALUE,
            Self::transform_values,
            unstructured_grid,
        )?;

        Ok(regular_grid)
    }


    pub fn get_file_url(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
    ) -> String {
        DwdIconFileUrlBuilder::build_single_level_file_url(fc_run, fc_step, &IconForecastParameter::U10m)
    }


    fn transform_values(value: f32) -> f32 {
        value
    }
}


#[cfg(test)]
mod tests {
    use crate::dwd::dwd_file_reader::dwd_icon_u_10m_reader::DwdIconU10mReader;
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
        let fc_step = MeteoForecastRunStep::new(0, "".to_string());

        // when
        let result = DwdIconU10mReader::get_file_url(&fc_run, &fc_step);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-d2/p/U_10M/r/2026-12-21T00%3A00/s/PT000H00M.grib2";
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
        let fc_step = MeteoForecastRunStep::new(20, "".to_string()); // TODO: get rid of this...

        // when
        let result = DwdIconU10mReader::get_file_url(&fc_run, &fc_step);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-eu/p/U_10M/r/2026-12-21T06%3A00/s/PT020H00M.grib2";
        assert_eq!(expected, result);
    }
}
