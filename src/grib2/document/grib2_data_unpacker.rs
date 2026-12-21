use derive_new::new;
use rust_aec::{AecFlags, AecParams, decode, flags_from_grib2_ccsds_flags};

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
        let bitmap = &doc.section6.bitmap;
        let raw_data_bytes = &doc.section7.data_bytes;
        let number_of_datapoints = doc.section3.number_of_datapoints;

        let (ref_value, c1, c2) = match &doc.section5.data_representation_template {
            DataRepresentationTemplate::GridPointDataSimplePacking(tpl) => {
                (tpl.reference_value, 2f32.powi(tpl.binary_scale_factor_e as i32), 10f32.powi(tpl.decimal_scale_factor_d as i32))
            }
            DataRepresentationTemplate::GridPointDataCcsdsCompression(tpl) => {
                (tpl.reference_value, 2f32.powi(tpl.binary_scale_factor_e as i32), 10f32.powi(tpl.decimal_scale_factor_d as i32))
            }
            _ => return Err(Grib2Error::InvalidData("invalid data representation template".to_string()))
        };

        if raw_data_bytes.is_empty() {
            return Ok(vec![missing_value; number_of_datapoints as usize]);
        }

        let is_present = |i: u32| bitmap.is_empty() || (bitmap[(i / 8) as usize] & (0b10000000 >> (i % 8)) > 0);

        let raw_values: Vec<u32> = match &doc.section5.data_representation_template {
            DataRepresentationTemplate::GridPointDataCcsdsCompression(tpl) => {
                let num_encoded = (0..number_of_datapoints).filter(|&i| is_present(i)).count();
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
                let msb = flags.contains(AecFlags::MSB);
                if decoded.len() < num_encoded * bytes_per_sample {
                    return Err(Grib2Error::InvalidData("ccsds decoded data too short".to_string()));
                }

                decoded
                    .chunks_exact(bytes_per_sample)
                    .take(num_encoded)
                    .map(|chunk| {
                        if msb {
                            chunk.iter().fold(0u32, |acc, &b| (acc << 8) | b as u32)
                        } else {
                            chunk.iter().rev().fold(0u32, |acc, &b| (acc << 8) | b as u32)
                        }
                    })
                    .collect()
            }
            // simple packing: 16-bit big-endian words
            _ => raw_data_bytes
                .chunks_exact(2)
                .map(|c| u16::from_be_bytes([c[0], c[1]]) as u32)
                .collect(),
        };

        let mut data_points: Vec<T> = Vec::with_capacity(number_of_datapoints as usize);
        let mut j = 0;

        for i in 0..number_of_datapoints {
            if is_present(i) {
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
}
