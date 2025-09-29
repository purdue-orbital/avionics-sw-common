// Barometer module
// TBD if the sensor is BMP280; We should probably use one that already has good rust drivers
// Authors:
// - add name here if you contribute
// 
// Contains:
// function(s) to read all data from barometer sensor (temp and pressure)
// function(s) to initialize and calibrate the sensor
// function(s) to convert data into altitude

/// Barometer reading module
pub mod baro {
    // use embedded_hal traits!!!!
    use embedded_hal::i2c::{I2c, Error as I2cError};

    
    // struct constructor should init
    // calibration and data reading should be separate methods
}