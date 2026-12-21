use std::io::Read;

use byteorder::{BigEndian, ReadBytesExt};

use crate::grib2::common::grib2_error::Grib2Error;
use crate::grib2::common::signed_number_reader::SignedNumberReader;
use crate::grib2::section5::data_representation_template_5_42::DataRepresentationTemplate5_42;
use crate::grib2::section5::original_field_type::OriginalFieldType;

pub struct DataRepresentationTemplate5_42Reader;


impl DataRepresentationTemplate5_42Reader {
    pub fn read(reader: &mut impl Read) -> Result<DataRepresentationTemplate5_42, Grib2Error> {
        let reference_value = reader.read_f32::<BigEndian>()?;
        let binary_scale_factor = SignedNumberReader::read(reader)?;
        let decimal_scale_factor = SignedNumberReader::read(reader)?;
        let number_of_bits = reader.read_u8()?;
        let original_field_type = DataRepresentationTemplate5_42Reader::read_original_field_type(reader)?;
        let ccsds_compression_mask = reader.read_u8()?;
        let block_size = reader.read_u8()?;
        let reference_sample_interval = reader.read_u16::<BigEndian>()?;

        let tpl = DataRepresentationTemplate5_42::new(
            reference_value,
            binary_scale_factor,
            decimal_scale_factor,
            number_of_bits,
            original_field_type,
            ccsds_compression_mask,
            block_size,
            reference_sample_interval,
        );

        return Ok(tpl);
    }


    fn read_original_field_type(reader: &mut impl Read) -> Result<OriginalFieldType, Grib2Error> {
        let value = reader.read_u8()?;
        let original_field_type = match value {
            0 => OriginalFieldType::FloatingPoint,
            1 => OriginalFieldType::Integer,
            255 => OriginalFieldType::Missing,
            _ => OriginalFieldType::Unknown(value)
        };

        return Ok(original_field_type);
    }
}


#[cfg(test)]
mod tests {
    use std::io::{BufReader, Cursor, Seek};

    use crate::grib2::section5::data_representation_template_5_42_reader::DataRepresentationTemplate5_42Reader;
    use crate::grib2::section5::original_field_type::OriginalFieldType;

    #[test]
    fn it_correctly_parses_template_5_42() {
        let mut reader = BufReader::new(Cursor::new([
            0x43, 0x7E, 0xB1, 0xD2, 0x80, 0x0A, 0x00, 0x00, 0x10, 0x00, 0x0E, 0x20, 0x00, 0x80, 0x00, 0x01,
            0x08, 0xB1, 0x06
        ]));

        let result = DataRepresentationTemplate5_42Reader::read(&mut reader);
        assert!(result.is_ok());

        let tpl = result.unwrap();
        assert_eq!(254.694611, tpl.reference_value);
        assert_eq!(-10, tpl.binary_scale_factor_e);
        assert_eq!(0, tpl.decimal_scale_factor_d);
        assert_eq!(16, tpl.number_of_bits);
        assert_eq!(OriginalFieldType::FloatingPoint, tpl.original_field_type);
        assert_eq!(14, tpl.ccsds_compression_mask);
        assert_eq!(32, tpl.block_size);
        assert_eq!(128, tpl.reference_sample_interval);

        assert_eq!(14, reader.stream_position().unwrap())
    }
}
