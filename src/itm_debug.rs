use cortex_m::peripheral;
pub fn itm_init(peripherals: &mut peripheral::Peripherals, core_hz: u32, swo_baud: u32) {
    unsafe {
        // Program the prescaler value for the baud rate of the Serial Wire Output
        // (SWO). Asynchronous Clock Prescaler Register, TPIU_ACPR [C1.10.4]
        let prescaler = core_hz / swo_baud - 1;
        peripherals.TPIU.acpr.write(prescaler);

        //Enable TRCENA bit in Debug Exeption an Monitor Control Register, DEMCR [C1.6.5]
        peripherals.DCB.enable_trace();
        //Enable required stimulus ports of the ITM in Trace Enable Registers, ITM_TER0-ITM_TER7 [C1.7.4]
        peripherals.ITM.ter[0].write(1); // This write 1 to 0th bit field of the ITM_TERO reister which
        // enables stimulus port 0
        //Select the protocol used for trace output in Selected Pin Protocol Register, TPIU_SPPR [C1.10.5]
        //peripherals.TPIU.sppr.write(0b01);
        //Write data to the ITM stimulus register, Stimulus Port registers, ITM_STIM0-ITM_STIM255 [C1.7.3]
    }
}

pub fn itm_print(peripheral: &mut peripheral::Peripherals, msg: &str) {
    let stim0 = &mut peripheral.ITM.stim[0];
    cortex_m::iprintln!(stim0, "{}", msg);
}