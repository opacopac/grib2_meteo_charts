#[derive(Debug, PartialEq, Clone)]
pub enum IconForecastParameter {
    Ceiling,
    Clc,
    Clct,
    ClctMod,
    Hhl,
    T2m,
    TotPrec,
    U,
    U10m,
    V,
    V10m,
    Vmax10m,
    Ww
}


impl IconForecastParameter {
    pub fn is_multilayer(&self) -> bool {
        matches!(self, Self::Clc | Self::U | Self::V)
    }

    pub fn is_time_independent(&self) -> bool {
        matches!(self, Self::Hhl)
    }
}
