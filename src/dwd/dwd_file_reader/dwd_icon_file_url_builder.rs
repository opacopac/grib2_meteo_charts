use crate::dwd::forecast_run::icon_forecast_parameter::IconForecastParameter;
use crate::meteo_common::meteo_forecast_model::MeteoForecastModel;
use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;

pub struct DwdIconFileUrlBuilder;


impl DwdIconFileUrlBuilder {
    // see also https://geoportal.dwd.de/info/nwp/paths
    pub const DWD_ICON_D2_BASE_URL: &str = "https://opendata.dwd.de/weather/nwp/v1/m/icon-d2/p/";
    pub const DWD_ICON_EU_BASE_URL: &str = "https://opendata.dwd.de/weather/nwp/v1/m/icon-eu/p/";
    pub const DWD_DATE_FORMAT: &str = "%Y-%m-%d";


    pub fn build_single_level_file_url(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
        fc_parameter: &IconForecastParameter,
    ) -> String {
        let base_url = Self::get_base_url(fc_run);
        let parameter_url_part = Self::get_parameter_url_part(fc_parameter);
        let run_url_part = Self::get_run_url_part(fc_run);
        let step_url_part = Self::get_step_url_part(fc_step);

        format!(
            "{}{}/r/{}/s/{}.grib2",
            base_url, parameter_url_part, run_url_part, step_url_part
        )
    }


    pub fn build_multi_level_file_url(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
        fc_parameter: &IconForecastParameter,
        level: usize,
    ) -> String {
        let base_url = Self::get_base_url(fc_run);
        let parameter_url_part = Self::get_parameter_url_part(fc_parameter);
        let run_url_part = Self::get_run_url_part(fc_run);
        let step_url_part = Self::get_step_url_part(fc_step);

        format!(
            "{}{}/lvt1/150/lv1/{}/r/{}/s/{}.grib2",
            base_url, parameter_url_part, level, run_url_part, step_url_part
        )
    }


    fn get_base_url(fc_run: &MeteoForecastRun) -> String {
        match fc_run.get_model() {
            MeteoForecastModel::IconD2 => Self::DWD_ICON_D2_BASE_URL.to_string(),
            MeteoForecastModel::IconEu => Self::DWD_ICON_EU_BASE_URL.to_string(),
            _ => panic!("Unsupported model for ICON data: {}", fc_run.get_model()),
        }
    }


    fn get_parameter_url_part(fc_parameter: &IconForecastParameter) -> &str {
        match fc_parameter {
            IconForecastParameter::Ceiling => "CEILING",
            IconForecastParameter::Clc => "CLC",
            IconForecastParameter::Clct => "CLCT",
            IconForecastParameter::ClctMod => "CLCT_MOD",
            IconForecastParameter::Hhl => "HHL",
            IconForecastParameter::T2m => "T_2M",
            IconForecastParameter::TotPrec => "TOT_PREC",
            IconForecastParameter::U => "U",
            IconForecastParameter::U10m => "U_10M",
            IconForecastParameter::V => "V",
            IconForecastParameter::V10m => "V_10M",
            IconForecastParameter::Vmax10m => "VMAX_10M",
            IconForecastParameter::Ww => "WW",
        }
    }


    fn get_run_url_part(fc_run: &MeteoForecastRun) -> String {
        format!(
            "{}T{}%3A00",
            fc_run.get_start_date().format(Self::DWD_DATE_FORMAT),
            fc_run.get_name()
        )
    }


    fn get_step_url_part(fc_step: &MeteoForecastRunStep) -> String {
        format!("PT{:03}H00M", fc_step.get_step_nr())
    }
}


#[cfg(test)]
mod tests {
    use crate::dwd::dwd_file_reader::dwd_icon_file_url_builder::DwdIconFileUrlBuilder;
    use crate::dwd::forecast_run::icon_forecast_parameter::IconForecastParameter;
    use crate::meteo_common::meteo_forecast_model::MeteoForecastModel;
    use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
    use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;
    use chrono::NaiveDate;

    #[test]
    fn it_creates_the_correct_single_level_icon_d2_file_url() {
        // given
        let fc_run = MeteoForecastRun::new(
            MeteoForecastModel::IconD2,
            NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(),
            "06".to_string(),
        );
        let fc_step = MeteoForecastRunStep::new(13, "".to_string());
        let fc_param = IconForecastParameter::T2m;

        // when
        let result = DwdIconFileUrlBuilder::build_single_level_file_url(&fc_run, &fc_step, &fc_param);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-d2/p/T_2M/r/2026-12-20T06%3A00/s/PT013H00M.grib2";
        assert_eq!(expected, result);
    }


    #[test]
    fn it_creates_the_correct_multi_level_icon_eu_file_url() {
        // given
        let fc_run = MeteoForecastRun::new(
            MeteoForecastModel::IconEu,
            NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(),
            "06".to_string(),
        );
        let fc_step = MeteoForecastRunStep::new(13, "".to_string());
        let fc_param = IconForecastParameter::Clc;
        let level = 32;

        // when
        let result = DwdIconFileUrlBuilder::build_multi_level_file_url(&fc_run, &fc_step, &fc_param, level);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-eu/p/CLC/lvt1/150/lv1/32/r/2026-12-20T06%3A00/s/PT013H00M.grib2";
        assert_eq!(expected, result);
    }


    #[test]
    fn it_creates_the_correct_multi_level_time_invariant_icon_d2_file_url() {
        // given
        let fc_run = MeteoForecastRun::new(
            MeteoForecastModel::IconD2,
            NaiveDate::from_ymd_opt(2026, 12, 20).unwrap(),
            "06".to_string(),
        );
        let fc_step = MeteoForecastRunStep::new(0, "".to_string());
        let fc_param = IconForecastParameter::Hhl;
        let level = 66;

        // when
        let result = DwdIconFileUrlBuilder::build_multi_level_file_url(&fc_run, &fc_step, &fc_param, level);

        // then
        let expected = "https://opendata.dwd.de/weather/nwp/v1/m/icon-d2/p/HHL/lvt1/150/lv1/66/r/2026-12-20T06%3A00/s/PT000H00M.grib2";
        assert_eq!(expected, result);
    }
}
