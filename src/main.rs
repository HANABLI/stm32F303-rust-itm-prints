#![no_std]
#![no_main]
#![allow(clippy::empty_loop)]
#![allow(dead_code)]

use core::cell::RefCell;

use cortex_m::interrupt;
use cortex_m::interrupt::Mutex;
//If you forget to import it, the compiler won't know which
//entry attribute you are referring to, and you'll get an error
use cortex_m_rt::{entry, exception};

use cortex_m::peripheral::Peripherals;
use cortex_m::peripheral::syst;
use panic_halt as _;

mod board;
mod gpio;
mod led;
mod mcu;
mod reg;
mod itm_debug;

static PERIPHERALS_GLOBAL: Mutex<RefCell<Option<Peripherals>>> = Mutex::new(RefCell::new(None));

#[entry]
fn main() -> ! {
    let core_hz:u32 = mcu::core_clock_hz();
    let swo_baud:u32 = 1_000_000;
    led::led_init(board::BLUE_LED_PORT, board::BLUE_LED_PIN);
    led::led_on(board::BLUE_LED_PORT, board::BLUE_LED_PIN);

    let mut peripherals = Peripherals::take().unwrap();

    itm_debug::itm_init(&mut peripherals, core_hz, swo_baud);

    systick_init(&mut peripherals.SYST, core_hz, 4);

    interrupt::free(|cs| {
        PERIPHERALS_GLOBAL.borrow(cs).replace(Some(peripherals));
    });

    interrupt::free(|cs| {
        if let Some(ref mut peripherals) = *PERIPHERALS_GLOBAL.borrow(cs).borrow_mut() 
        {
            itm_debug::itm_print(peripherals, "This is message 1 from main");
        }

    });

    loop { /* .. */ }
}

fn systick_init(systick: &mut cortex_m::peripheral::SYST, core_hz: u32, tick_hz: u32) {
    systick.set_clock_source(syst::SystClkSource::Core);
    let reload = core_hz / tick_hz - 1;
    systick.set_reload(reload);
    systick.clear_current();
    systick.enable_interrupt();
    systick.enable_counter();
}



#[exception]
fn SysTick() {
    interrupt::free(|cs| {
        if let Some(ref mut peripherals) = *PERIPHERALS_GLOBAL.borrow(cs).borrow_mut() {
            itm_debug::itm_print(peripherals,"Message from systick interrupt");
        }
    });
    led::led_toggle(board::BLUE_LED_PORT, board::BLUE_LED_PIN);
}
