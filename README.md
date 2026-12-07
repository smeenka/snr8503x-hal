# snr8503x-hal

A hal layer for the chip LKS32MC03x as found on cheap chinese motordriver boards.
Note that the name for this hall is very likely incorrect, as it is the name of the board, and not the name of the chip.
The stm32g0xx-hal is taken as example.

The data sheet used, to create this Hal is LKS32MC03x_User_Manual_EN_v1.81.pdf

The pac layer is copied from https://github.com/qnnnnez/snr8503x-rs.
Adapted is file SNR850-pac/src/lib.rs: Added support for interrupts.
Posseble this change should be made to the source file, which does generate the pac.

This hal library does not have the pretention of being complete. 
Only a minimal set, needed to the get the target board snr8503 up and running is available.

Not yet implemented:
* DMA
* Channels
* Advanced motor configuration with the mcpwm timer
* Emergency setup for the motor
* embedded-hal trait implementation
--------

## Build

### Starting:

    > rustup target add thumbv6m-none-eabi
    > rustup component add llvm-tools-preview
    > cargo install cargo-binutils

### Building

    > cargo build --release 

### Examples

In the github repository there are several binaries eamples which can be run on the snr8503 target board.
See readme in the examples directory for more info.

### Serial communication

Due to the possible error on the 48 Mhz clock of about 1 a 2 percent, serial communication on 115200 baud can be challaging.
With 2% clock error, a serie of 10 bytes does have already 20& clock error, which is cumbersome.

Note that one cannot solve this error with 2 stop bits, instead of one. The problem stays the same.

The serial in hal will add 1 us of time after each send byte (10 % of baudrate) to compensate for the clock error.

For reliable receiving, the master computer should also add a few us time after each send byte. 

A different approach is measuring the actual bit time with an ossciloscope or logiscope, and correct the baudrate, until the measured baudrate is exact.
