use crate::grib2::section5::data_representation_template_5_0::DataRepresentationTemplate5_0;
use crate::grib2::section5::data_representation_template_5_42::DataRepresentationTemplate5_42;

#[derive(Debug)]
pub enum DataRepresentationTemplate {
    GridPointDataSimplePacking(DataRepresentationTemplate5_0),
    GridPointDataCcsdsCompression(DataRepresentationTemplate5_42),
    Missing,
    Unknown(u16),
}
