use crate::dwd::dwd_file_reader::dwd_icon_file_url_builder::DwdIconFileUrlBuilder;
use crate::dwd::forecast_run::icon_forecast_parameter::IconForecastParameter;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::converter::file_to_grid_converter::FileToGridConverter;
use crate::meteo_chart::meteo_layer::meteo_temp_2m_layer::MeteoTemp2mLayer;
use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;


pub struct DwdIconT2mReader;


impl DwdIconT2mReader {
    const MISSING_VALUE: f32 = -1.0;


    pub fn read_layer(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
        unstructured_grid: &UnstructuredGrid,
    ) -> Result<MeteoTemp2mLayer, Grib2Error> {
        let regular_grid = FileToGridConverter::read_unstructured_grid_from_file_and_transform(
            &Self::get_file_url(fc_run, fc_step),
            Self::MISSING_VALUE,
            Self::transform_values,
            unstructured_grid,
        )?;
        let layer = MeteoTemp2mLayer::new(regular_grid);

        Ok(layer)
    }


    pub fn get_file_url(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
    ) -> String {
        DwdIconFileUrlBuilder::build_single_level_file_url(fc_run, fc_step, &IconForecastParameter::T2m)
    }


    fn transform_values(value: f32) -> f32 {
        value
    }
}


#[cfg(test)]
mod tests {
    use crate::dwd::dwd_file_reader::dwd_icon_t_2m_reader::DwdIconT2mReader;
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
        let result = DwdIconT2mReader::get_file_url(&fc_run, &fc_step);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-d2/p/T_2M/r/2026-12-21T00%3A00/s/PT000H00M.grib2";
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
        let fc_step = MeteoForecastRunStep::new(75, "".to_string()); // TODO: get rid of this...

        // when
        let result = DwdIconT2mReader::get_file_url(&fc_run, &fc_step);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-eu/p/T_2M/r/2026-12-21T06%3A00/s/PT075H00M.grib2";
        assert_eq!(expected, result);
    }
}
