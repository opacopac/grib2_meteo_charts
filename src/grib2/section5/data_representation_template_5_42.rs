use derive_new::new;

use crate::grib2::section5::original_field_type::OriginalFieldType;

#[derive(Debug, new)]
pub struct DataRepresentationTemplate5_42 {
    pub reference_value: f32,
    pub binary_scale_factor_e: i16,
    pub decimal_scale_factor_d: i16,
    pub number_of_bits: u8,
    pub original_field_type: OriginalFieldType,
    pub ccsds_compression_mask: u8,
    pub block_size: u8,
    pub reference_sample_interval: u16
}
