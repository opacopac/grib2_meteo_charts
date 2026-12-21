use derive_new::new;

use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::document::grib2_document::Grib2Document;
use crate::grib2::section5::data_representation_template::DataRepresentationTemplate;

#[derive(new)]
pub struct Grib2DataUnpacker {}


impl Grib2DataUnpacker {
    pub fn unpack_data_points<T: Copy>(
        doc: &Grib2Document,
        missing_value: T,
        transform_fn: fn(f32) -> T,
    ) -> Result<Vec<T>, Grib2Error> {
        let (ref_value, c1, c2) = match &doc.section5.data_representation_template {
            DataRepresentationTemplate::GridPointDataSimplePacking(tpl) => {
                let c1 = 2f32.powi(tpl.binary_scale_factor_e as i32);
                let c2 = 10f32.powi(tpl.decimal_scale_factor_d as i32);

                (tpl.reference_value, c1, c2)
            }
            /*DataRepresentationTemplate::GridPointDataCcsdsCompression(tpl) => {
                // TODO: unpack
                let c1 = 2f32.powi(tpl.binary_scale_factor_e as i32);
                let c2 = 10f32.powi(tpl.decimal_scale_factor_d as i32);

                (tpl.reference_value, c1, c2)
            }*/
            _ => return Err(Grib2Error::InvalidData("invalid data representation template".to_string()))
        };

        let bitmap = &doc.section6.bitmap;
        let raw_data_points = &doc.section7.data_bytes;

        if raw_data_points.is_empty() {
            return Ok(vec![missing_value; doc.section3.number_of_datapoints as usize]);
        }

        let mut data_points: Vec<T> = vec![];
        let mut j = 0;

        for i in 0..doc.section3.number_of_datapoints {
            if bitmap.is_empty() || (bitmap[(i / 8) as usize] & (0b10000000 >> (i % 8)) > 0) {
                let raw_value = raw_data_points[j] as f32;
                let data_value = (ref_value + raw_value * c1) as f32 / c2;
                let data_value_transformed = transform_fn(data_value);
                data_points.push(data_value_transformed);
                j += 1;
            } else {
                data_points.push(missing_value);
            }
        }

        Ok(data_points)
    }
}
