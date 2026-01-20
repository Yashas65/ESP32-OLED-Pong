use esp_idf_svc::hal::{
    delay::FreeRtos,
    i2c::*,
    peripherals::Peripherals,
    units::FromValueType,
    adc::{
        oneshot::{
            config::Calibration,
            AdcChannelDriver,
            AdcDriver,
            config::AdcChannelConfig,
        },
        attenuation,    
    },
    gpio::PinDriver,
};
use embedded_graphics::{
    mono_font::{ascii::{FONT_10X20}, MonoTextStyle},
    pixelcolor::BinaryColor,
    prelude::*,
    text::Text,
    primitives::{Circle, Rectangle ,  PrimitiveStyle},

};

use sh1106::{prelude::*, Builder};



fn main() -> anyhow::Result<()> {
    esp_idf_svc::sys::link_patches();
    esp_idf_svc::log::EspLogger::initialize_default();
    log::info!("Hello, world!");
    
    log::info!("this is gonna be crazy shit");
    

    
    let peripherals = Peripherals::take().unwrap();
    //i2c display
    let sda = peripherals.pins.gpio21;
    let scl = peripherals.pins.gpio22;
    
    // Bind the log crate to the ESP Logging facilities

    let i2c_config = I2cConfig::new().baudrate(400.kHz().into());
    let i2c = I2cDriver::new(peripherals.i2c0, sda, scl, &i2c_config).unwrap();
    
    let mut display: GraphicsMode<_> = Builder::new().connect_i2c(i2c).into();
    display.init().unwrap();
    display.flush().unwrap();
    
    let text_style = MonoTextStyle::new(&FONT_10X20, BinaryColor::On);
//--------------------------------------------------------------------------------------
// ----------------------------JOYSTICK SETTINGS ----------------------------------------
//______________________________________________________________________________________    
    

    // adc config
    let config = AdcChannelConfig {
        attenuation: attenuation::DB_6,
        calibration: Calibration::default(),
        ..Default::default()
    };
    //seperatng both the joysticks  to different chanels to avoid ghost reading oor adc bleedng;
    //ADC
    let adc1 = AdcDriver::new(peripherals.adc1)?;

    let adc2 = AdcDriver::new(peripherals.adc2)?;

    //--------------------------------LEFT JOYSTICK------------------------------------------
    //axes
    let mut left_joystick_x =  AdcChannelDriver::new(&adc1, peripherals.pins.gpio34 , &config)?;
    let mut left_joystick_y =  AdcChannelDriver::new(&adc1, peripherals.pins.gpio35 , &config)?;

    //--------------------------------RIGHT JOYSTICK----------------------------------------------
    //axes
    let mut right_joystick_x = AdcChannelDriver::new(&adc2, peripherals.pins.gpio15 , &config)?;    
    let mut right_joystick_y = AdcChannelDriver::new(&adc2, peripherals.pins.gpio2 , &config)?;

    //celeratng bth 
    let mut left_y_sum = 0;
    let mut left_x_sum = 0;
    let mut right_x_sum = 0;
    let mut right_y_sum = 0;
    
    Text::new("CALIBRATING \n JOYSTCKS", Point::new(10, 30), text_style)
        .draw(&mut display)
        .unwrap();
    display.flush().unwrap();
 
for _ in 0..20 {
    left_x_sum += adc2.read(&mut left_joystick_x).unwrap_or(0);
        FreeRtos::delay_ms(5);
    left_y_sum += adc2.read(&mut left_joystick_y).unwrap_or(0);
        FreeRtos::delay_ms(5);
    right_x_sum += adc1.read(&mut right_joystick_x).unwrap_or(0);
        FreeRtos::delay_ms(5);
    right_y_sum += adc1.read(&mut right_joystick_y).unwrap_or(0);
    FreeRtos::delay_ms(5);
    
}
    //joystick setup 

    
    let LEFT_JOYSTICK_CENTER_X  = (left_x_sum/20)as i32;
    let LEFT_JOYSTICK_CENTER_Y  = (left_y_sum/20) as i32;
    let RIGHT_JOYSTICK_CENTER_X  = (right_x_sum/20) as i32;
    let RIGHT_JOYSTICK_CENTER_Y  = (right_y_sum/20) as i32;
    
    const JOYSTICK_DEADZONE: i32 = 50;
    const MOVE_SP: i32 = 1;
    
    
    let mut left_x : i32 = 10;
    let mut left_y : i32 = 20;

    let mut right_x : i32 = 120;
    let mut right_y : i32 = 20;
    const distance_in_center_line :i32 = 10; //including the length of a bar which is currently 5+5
    let mut y_of_center_line :i32 = 5;
    loop {
        display.clear();
        
            // delay is added to avoid ghosts
        //--------------TAKING READINGS FOR BOTH JOYSTCKS---------------------------
        //left
        let _  = adc1.read(&mut left_joystick_y).ok();
        let reading_of_left_joystick_y  = adc1.read(&mut left_joystick_y).unwrap_or(0);
        FreeRtos::delay_ms(5);
        //right        
        let _ = adc2.read(&mut right_joystick_y).ok();

        let reading_of_right_joystick_y  = adc2.read(&mut right_joystick_y).unwrap_or(0);
        FreeRtos::delay_ms(5);
        
        log::info!(" left: {} , right:  {}", reading_of_left_joystick_y, reading_of_right_joystick_y);

        // ---------------------MOVEMENTS--------------------------------------------
        // d = small change in  , (mathematics) 
        //left
        let left_dy = (reading_of_left_joystick_y as i32)-(LEFT_JOYSTICK_CENTER_Y as i32);
        
        left_y = left_y.clamp(5,50);
        if left_dy.abs() > JOYSTICK_DEADZONE{
            left_y += (left_dy /300) * MOVE_SP
        }
        //right

        let right_dy = (reading_of_right_joystick_y as i32)-(RIGHT_JOYSTICK_CENTER_Y as i32);
        
        right_y = right_y.clamp(5,50);
        if right_dy.abs() > JOYSTICK_DEADZONE{
            right_y += (right_dy /300) * MOVE_SP
        }

        
        let player_1 = Rectangle::new(Point::new(20,left_y), Size::new(5,20))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On,1));
        player_1.draw(&mut display).unwrap();

        let player_2 = Rectangle::new(Point::new(110,right_y), Size::new(5,20))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On,1));
        player_2.draw(&mut display).unwrap();

        let center_line = Rectangle::new(Point::new(63,0), Size::new(2,64))
            .into_styled(PrimitiveStyle::with_stroke(BinaryColor::On,1));
        center_line.draw(&mut display).unwrap();
        //display.flush().unwrap();
        //y_of_center_line += distance_in_center_line;

        display.flush().unwrap();
/*
        Circle::new(Point::new(left_x.into(),left_y.into()),10)
            .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
            .draw(&mut display)
            .unwrap();
        display.flush().unwrap();
    
        Circle::new(Point::new(right_x.into(),right_y.into()),10)
            .into_styled(PrimitiveStyle::with_fill(BinaryColor::On))
            .draw(&mut display)
            .unwrap();
    
        display.flush().unwrap();
        
        
*/
        FreeRtos::delay_ms(100);
        
    }
}