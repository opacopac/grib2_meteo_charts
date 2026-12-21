use derive_new::new;
use rust_aec::{AecFlags, AecParams, decode, flags_from_grib2_ccsds_flags};

use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::document::grib2_document::Grib2Document;
use crate::grib2::section5::data_representation_template::DataRepresentationTemplate;
use crate::grib2::section5::data_representation_template_5_0::DataRepresentationTemplate5_0;
use crate::grib2::section5::data_representation_template_5_42::DataRepresentationTemplate5_42;

#[derive(new)]
pub struct Grib2DataUnpacker {}


impl Grib2DataUnpacker {
    pub fn unpack_data_points<T: Copy>(
        doc: &Grib2Document,
        missing_value: T,
        transform_fn: fn(f32) -> T,
    ) -> Result<Vec<T>, Grib2Error> {
        let raw_data_bytes = &doc.section7.data_bytes;
        let number_of_datapoints = doc.section3.number_of_datapoints;

        if raw_data_bytes.is_empty() {
            return Ok(vec![missing_value; number_of_datapoints as usize]);
        }

        let bitmap = &doc.section6.bitmap;
        let is_not_masked = |i: u32| bitmap.is_empty() || (bitmap[(i / 8) as usize] & (0b10000000 >> (i % 8)) > 0);

        let (ref_value, c1, c2, raw_values) = match &doc.section5.data_representation_template {
            DataRepresentationTemplate::GridPointDataSimplePacking(tpl) => {
                (
                    tpl.reference_value,
                    2f32.powi(tpl.binary_scale_factor_e as i32),
                    10f32.powi(tpl.decimal_scale_factor_d as i32),
                    Self::unpack_simple(tpl, raw_data_bytes)?
                )
            }
            DataRepresentationTemplate::GridPointDataCcsdsCompression(tpl) => {
                let num_encoded = (0..number_of_datapoints).filter(|&i| is_not_masked(i)).count();
                (
                    tpl.reference_value,
                    2f32.powi(tpl.binary_scale_factor_e as i32),
                    10f32.powi(tpl.decimal_scale_factor_d as i32),
                    Self::unpack_ccsds(tpl, raw_data_bytes, num_encoded)?
                )
            }
            _ => return Err(Grib2Error::InvalidData("invalid data representation template".to_string()))
        };

        let mut data_points: Vec<T> = Vec::with_capacity(number_of_datapoints as usize);
        let mut j = 0;

        for i in 0..number_of_datapoints {
            if is_not_masked(i) {
                let raw_value = *raw_values.get(j)
                    .ok_or_else(|| Grib2Error::InvalidData("not enough data values".to_string()))? as f32;
                let data_value = (ref_value + raw_value * c1) / c2;
                data_points.push(transform_fn(data_value));
                j += 1;
            } else {
                data_points.push(missing_value);
            }
        }

        Ok(data_points)
    }


    fn unpack_simple(
        tpl: &DataRepresentationTemplate5_0,
        raw_data_bytes: &[u8],
    ) -> Result<Vec<u32>, Grib2Error> {
        if tpl.number_of_bits == 0 || tpl.number_of_bits % 8 != 0 || tpl.number_of_bits > 32 {
            return Err(Grib2Error::InvalidData(
                format!("unsupported number of bits for simple packing: {}", tpl.number_of_bits)
            ));
        }

        let raw_values = raw_data_bytes
            .chunks_exact((tpl.number_of_bits / 8) as usize)
            .map(|chunk| chunk.iter().fold(0u32, |acc, &b| (acc << 8) | b as u32))
            .collect();

        Ok(raw_values)
    }


    fn unpack_ccsds(
        tpl: &DataRepresentationTemplate5_42,
        raw_data_bytes: &[u8],
        num_encoded: usize,
    ) -> Result<Vec<u32>, Grib2Error> {
        let flags = flags_from_grib2_ccsds_flags(tpl.ccsds_compression_mask);
        let params = AecParams::new(
            tpl.number_of_bits,
            tpl.block_size as u32,
            tpl.reference_sample_interval as u32,
            flags,
        );
        let decoded = decode(raw_data_bytes, params, num_encoded)
            .map_err(|e| Grib2Error::InvalidData(format!("ccsds decoding failed: {}", e)))?;
        let bytes_per_sample = match tpl.number_of_bits {
            0..=8 => 1,
            9..=16 => 2,
            17..=24 if flags.contains(AecFlags::DATA_3BYTE) => 3,
            _ => 4,
        };
        if decoded.len() < num_encoded * bytes_per_sample {
            return Err(Grib2Error::InvalidData("ccsds decoded data too short".to_string()));
        }

        let msb = flags.contains(AecFlags::MSB);
        let raw_values = decoded
            .chunks_exact(bytes_per_sample)
            .take(num_encoded)
            .map(|chunk| {
                if msb {
                    chunk.iter().fold(0u32, |acc, &b| (acc << 8) | b as u32)
                } else {
                    chunk.iter().rev().fold(0u32, |acc, &b| (acc << 8) | b as u32)
                }
            })
            .collect();

        Ok(raw_values)
    }
}
