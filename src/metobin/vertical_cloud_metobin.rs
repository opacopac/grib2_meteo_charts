use crate::meteo_chart::meteo_layer::meteo_vertical_cloud_layer::MeteoVerticalCloudLayer;
use crate::meteo_common::meteo_forecast_renderer_helper::MeteoForecastFileHelper;
use crate::meteo_common::meteo_forecast_run::MeteoForecastRun;
use crate::metobin::meteobin_error::MeteoBinError;
use crate::metobin::meteobin_type::MeteobinType;
use log::debug;
use std::fs;
use std::fs::File;
use std::io::{BufWriter, Write};


pub struct VerticalCloudMeteobin {}


impl VerticalCloudMeteobin {
    const MISSING_VALUE: u8 = 255;


    pub fn create_meteobin_file(
        layer: &MeteoVerticalCloudLayer,
        fc_run: &MeteoForecastRun,
        step_nr: usize,
    ) -> Result<(), MeteoBinError> {
        let path = MeteoForecastFileHelper::get_output_path(fc_run, step_nr, layer.get_type());
        let filename = format!(
            "{}{}",
            &path,
            MeteobinType::VerticalClouds.get_output_file()
        );

        debug!("writing vertical cloud meteobin file {}", &filename);

        fs::create_dir_all(&path)?;
        let mut file = BufWriter::new(File::create(&filename)?);
        Self::write_bin_values(layer, &mut file)?;
        file.flush()?;

        Ok(())
    }


    fn write_bin_values<W: Write>(layer: &MeteoVerticalCloudLayer, writer: &mut W) -> Result<(), MeteoBinError> {
        let (dim_x, dim_y, dim_level) = layer.get_grid_dimensions();
        let mut out_values: Vec<u8> = Vec::with_capacity(dim_x * dim_level * 2);
        for y in 0..dim_y {
            out_values.clear();
            for x in 0..dim_x {
                for level in 0..dim_level {
                    let hhl_value = layer.get_hhl_value(x, y, level);
                    if hhl_value.is_some() {
                        out_values.push(hhl_value.unwrap());
                    } else {
                        out_values.push(Self::MISSING_VALUE);
                    }

                    let clc_value = layer.get_clc_value(x, y, level);
                    if clc_value.is_some() {
                        out_values.push(clc_value.unwrap());
                    } else {
                        out_values.push(Self::MISSING_VALUE);
                    }
                }
            }
            writer.write_all(&out_values)?;
        }

        Ok(())
    }
}
