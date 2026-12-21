use crate::dwd::dwd_file_reader::dwd_icon_u_10m_reader::DwdIconU10mReader;
use crate::dwd::dwd_file_reader::dwd_icon_v_10m_reader::DwdIconV10mReader;
use crate::dwd::dwd_file_reader::dwd_icon_vmax_10m_reader::DwdIconVmax10mReader;
use crate::geo::grid::unstructured_grid::UnstructuredGrid;
use crate::meteo_chart::forecast_renderer::meteo_chart_error::MeteoChartError;
use crate::meteo_chart::meteo_layer::meteo_wind_10m_layer::MeteoWind10mLayer;
use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
use crate::meteo_common::meteo_forecast_run_step::MeteoForecastRunStep;


pub struct DwdIconWind10mReader;


impl DwdIconWind10mReader {
    pub fn read_layer(
        fc_run: &MeteoForecastRun,
        fc_step: &MeteoForecastRunStep,
        unstructured_grid: &UnstructuredGrid,
    ) -> Result<MeteoWind10mLayer, MeteoChartError> {
        let grid_u = DwdIconU10mReader::read_grid(fc_run, fc_step, unstructured_grid)?;
        let grid_v = DwdIconV10mReader::read_grid(fc_run, fc_step, unstructured_grid)?;
        let grid_gusts = DwdIconVmax10mReader::read_grid(fc_run, fc_step, unstructured_grid)?;

        let layer = MeteoWind10mLayer::new(grid_u, grid_v, Some(grid_gusts))?;

        Ok(layer)
    }
}
